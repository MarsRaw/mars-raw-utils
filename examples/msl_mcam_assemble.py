#!/usr/bin/env python3
"""
mastcam_mosaic.py - Automatically align and blend Curiosity MastCam frames
into a mosaic when no camera model / pointing information is available.

Note: Claude wrote this from a set of sample input files and I have not reviewed the code. 
Seems to work well on MSL Sol 5073 test files, but that's about the extent of testing.

Pipeline
  1. Load images (8/16-bit TIFF/PNG/JPG), build an 8-bit contrast-normalised
     copy for feature detection (the 16-bit data is kept for the final output).
  2. SIFT features + ratio-test matching between every pair of images,
     RANSAC to fit a homography (or affine) for each pair, keep only pairs
     with enough geometrically-consistent inliers.
  3. Build the match graph, take the maximum-spanning-tree to get initial
     transforms into a common frame, then globally refine ALL inlier matches
     together (robust least squares) so errors don't accumulate along a chain.
  4. Per-image, per-channel gain compensation from overlap statistics.
  5. Warp (in float, full bit depth), Voronoi seams, and Laplacian-pyramid
     multi-band blending.
  6. Write a 16-bit TIFF, an 8-bit preview PNG and a JSON file of the solved
     transforms.

Usage
  python mastcam_mosaic.py /path/to/*.tif -o mosaic
  python mastcam_mosaic.py frames/ -o mosaic --model affine --min-inliers 25

Requires: numpy, opencv-python (>=4.5, with SIFT), tifffile, scipy
  pip install numpy opencv-python tifffile scipy

Notes
  * Camera-down / near-field Mastcam scenes have strong parallax-free
    structure only if the mast is just panning, so the default model is a
    full homography; use --model affine if you see perspective "fanning".
  * Rotation about the mast is NOT assumed, so no focal length is needed.
"""
import argparse
import glob
import json
import os
import sys

import cv2
import numpy as np
import tifffile
from scipy.optimize import least_squares
from scipy.sparse.csgraph import minimum_spanning_tree
from scipy.sparse import csr_matrix

# --------------------------------------------------------------------------
# I/O
# --------------------------------------------------------------------------

def expand_inputs(items):
    files = []
    for it in items:
        if os.path.isdir(it):
            for ext in ("tif", "tiff", "png", "jpg", "jpeg"):
                files += glob.glob(os.path.join(it, f"*.{ext}"))
        else:
            files += glob.glob(it) or [it]
    files = sorted(set(f for f in files if not f.endswith(".json")))
    return files


def load_image(path):
    """Return float32 RGB image scaled to 0..1 (regardless of source depth)."""
    if path.lower().endswith((".tif", ".tiff")):
        a = tifffile.imread(path)
    else:
        a = cv2.imread(path, cv2.IMREAD_UNCHANGED)
        if a is not None and a.ndim == 3:
            a = a[:, :, ::-1]
    if a is None:
        raise IOError(f"cannot read {path}")
    if a.ndim == 2:
        a = np.stack([a] * 3, -1)
    if a.ndim == 3 and a.shape[0] in (3, 4) and a.shape[0] < a.shape[-1]:
        a = np.moveaxis(a, 0, -1)  # planar -> interleaved
    a = a[:, :, :3]
    if a.dtype == np.uint16:
        a = a.astype(np.float32) / 65535.0
    elif a.dtype == np.uint8:
        a = a.astype(np.float32) / 255.0
    else:
        a = a.astype(np.float32)
        a /= max(a.max(), 1e-6)
    return np.ascontiguousarray(a)


def valid_mask(img, border=6):
    """Pixels that are real data (not black fill / frame edge)."""
    m = (img.max(axis=2) > 0.0015).astype(np.uint8)
    m = cv2.morphologyEx(m, cv2.MORPH_OPEN, np.ones((5, 5), np.uint8))
    # shave the very edge where vignetting / resampling artefacts live
    m[:border, :] = 0
    m[-border:, :] = 0
    m[:, :border] = 0
    m[:, -border:] = 0
    return m


def detection_gray(img, mask):
    """8-bit, locally contrast-normalised luminance for feature detection."""
    g = img.mean(axis=2)
    lo, hi = np.percentile(g[mask > 0], (1, 99.5)) if mask.any() else (0, 1)
    g = np.clip((g - lo) / max(hi - lo, 1e-6), 0, 1)
    g8 = (g * 255).astype(np.uint8)
    clahe = cv2.createCLAHE(clipLimit=3.0, tileGridSize=(8, 8))
    return clahe.apply(g8)

# --------------------------------------------------------------------------
# Feature matching
# --------------------------------------------------------------------------

def detect_all(imgs, masks, nfeat):
    sift = cv2.SIFT_create(nfeatures=nfeat, contrastThreshold=0.01)
    feats = []
    for im, m in zip(imgs, masks):
        g = detection_gray(im, m)
        kp, des = sift.detectAndCompute(g, m * 255)
        pts = np.float32([k.pt for k in kp]) if kp else np.zeros((0, 2), np.float32)
        feats.append((pts, des))
    return feats


def match_pair(fa, fb, model, ratio, ransac_px):
    pa, da = fa
    pb, db = fb
    if da is None or db is None or len(pa) < 8 or len(pb) < 8:
        return None
    bf = cv2.BFMatcher(cv2.NORM_L2)
    # mutual ratio test
    ab = bf.knnMatch(da, db, k=2)
    ba = bf.knnMatch(db, da, k=2)
    good_ba = {m[0].queryIdx: m[0].trainIdx for m in ba
               if len(m) == 2 and m[0].distance < ratio * m[1].distance}
    pairs = []
    for m in ab:
        if len(m) == 2 and m[0].distance < ratio * m[1].distance:
            if good_ba.get(m[0].trainIdx) == m[0].queryIdx:
                pairs.append((m[0].queryIdx, m[0].trainIdx))
    if len(pairs) < 8:
        return None
    src = pa[[p[0] for p in pairs]]
    dst = pb[[p[1] for p in pairs]]
    if model == "affine":
        H2, inl = cv2.estimateAffine2D(src, dst, method=cv2.RANSAC,
                                       ransacReprojThreshold=ransac_px,
                                       maxIters=5000, confidence=0.999)
        if H2 is None:
            return None
        H = np.vstack([H2, [0, 0, 1]])
    else:
        H, inl = cv2.findHomography(src, dst, cv2.USAC_MAGSAC, ransac_px,
                                    maxIters=5000, confidence=0.999)
        if H is None:
            return None
    inl = inl.ravel().astype(bool)
    return H, src[inl], dst[inl]


def build_graph(feats, args):
    n = len(feats)
    edges = {}
    for i in range(n):
        for j in range(i + 1, n):
            r = match_pair(feats[i], feats[j], args.model, args.ratio, args.ransac_px)
            if r is None:
                continue
            H, s, d = r
            if len(s) >= args.min_inliers:
                edges[(i, j)] = (H, s, d)
                print(f"  pair {i:2d}-{j:2d}: {len(s):4d} inliers")
    return edges

# --------------------------------------------------------------------------
# Global alignment
# --------------------------------------------------------------------------

def initial_transforms(n, edges):
    """Chain pairwise transforms along the max-inlier spanning tree.
    Returns list of 3x3 matrices mapping image k -> reference frame."""
    W = np.zeros((n, n))
    for (i, j), (_, s, _) in edges.items():
        W[i, j] = W[j, i] = len(s)
    if W.sum() == 0:
        raise RuntimeError("No overlapping image pairs found.")
    # MST on cost = 1/(inliers)
    C = np.where(W > 0, 1.0 / np.maximum(W, 1), 0)
    T = minimum_spanning_tree(csr_matrix(C)).toarray()
    T = np.maximum(T, T.T)
    # reference = most connected image
    ref = int(np.argmax((W > 0).sum(1)))
    M = [None] * n
    M[ref] = np.eye(3)
    stack = [ref]
    while stack:
        a = stack.pop()
        for b in np.nonzero(T[a])[0]:
            if M[b] is not None:
                continue
            if (a, b) in edges:      # H maps a -> b
                Hab = edges[(a, b)][0]
                Hba = np.linalg.inv(Hab)
            else:                    # stored as (b, a): maps b -> a
                Hba = edges[(b, a)][0]
            M[b] = M[a] @ Hba        # b -> ref
            stack.append(b)
    return M, ref


def refine(M, ref, edges, model, loss_px):
    """Joint robust refinement of all transforms on all inlier matches."""
    n = len(M)
    idx = [k for k in range(n) if M[k] is not None and k != ref]
    npar = 6 if model == "affine" else 8

    def to_params(H):
        H = H / H[2, 2]
        return H.ravel()[:npar]

    def to_H(p):
        h = np.zeros(9)
        h[:npar] = p
        h[8] = 1.0
        return h.reshape(3, 3)

    x0 = np.concatenate([to_params(M[k]) for k in idx])

    def project(H, pts):
        p = np.c_[pts, np.ones(len(pts))] @ H.T
        return p[:, :2] / p[:, 2:3]

    def resid(x):
        Hs = {ref: np.eye(3)}
        for q, k in enumerate(idx):
            Hs[k] = to_H(x[q * npar:(q + 1) * npar])
        out = []
        for (i, j), (_, s, d) in edges.items():
            if i not in Hs or j not in Hs:
                continue
            out.append((project(Hs[i], s) - project(Hs[j], d)).ravel())
        return np.concatenate(out)

    # Normalise parameter scales so the optimiser behaves
    r0 = resid(x0)
    print(f"  refinement: rms {np.sqrt(np.mean(r0**2)):.2f}px before", end="")
    sol = least_squares(resid, x0, loss="huber", f_scale=loss_px,
                        x_scale="jac", max_nfev=200)
    r1 = resid(sol.x)
    print(f", {np.sqrt(np.mean(r1**2)):.2f}px after")
    out = list(M)
    for q, k in enumerate(idx):
        out[k] = to_H(sol.x[q * npar:(q + 1) * npar])
    return out

# --------------------------------------------------------------------------
# Canvas, warping, gain, blending
# --------------------------------------------------------------------------

def canvas_geometry(Hs, shapes, max_pixels):
    """Bounding box of all warped images, with a scale limit."""
    allpts = []
    for H, (h, w) in zip(Hs, shapes):
        c = np.float32([[0, 0], [w, 0], [w, h], [0, h]])
        p = cv2.perspectiveTransform(c[None], H)[0]
        allpts.append(p)
    allpts = np.vstack(allpts)
    x0, y0 = np.floor(allpts.min(0))
    x1, y1 = np.ceil(allpts.max(0))
    W, Hh = x1 - x0, y1 - y0
    s = min(1.0, np.sqrt(max_pixels / (W * Hh)))
    T = np.array([[s, 0, -x0 * s], [0, s, -y0 * s], [0, 0, 1]])
    return T, (int(np.ceil(W * s)), int(np.ceil(Hh * s)))


def gain_compensate(warped, masks, sigma_n=10.0 / 255, sigma_g=0.1):
    """Brown & Lowe style per-image, per-channel gains from overlap means.
    Minimises sum_ij N_ij[(g_i*I_ij - g_j*I_ji)^2/sn^2 + (1-g_i)^2/sg^2 + (1-g_j)^2/sg^2].
    `warped` are uint16 (0..65535) canvases."""
    n = len(warped)
    stats = {}
    for i in range(n):
        for j in range(i + 1, n):
            ov = (masks[i] & masks[j]).astype(bool)
            N = int(ov.sum())
            if N < 200:
                continue
            Ii = warped[i][ov].astype(np.float64).mean(0) / 65535.0
            Ij = warped[j][ov].astype(np.float64).mean(0) / 65535.0
            stats[(i, j)] = (N, Ii, Ij)
    gains = np.ones((n, 3))
    for c in range(3):
        A = np.zeros((n, n))
        b = np.zeros(n)
        for (i, j), (N, Ii, Ij) in stats.items():
            w = N / sigma_n ** 2
            p = N / sigma_g ** 2
            A[i, i] += w * Ii[c] ** 2 + p
            A[j, j] += w * Ij[c] ** 2 + p
            A[i, j] -= w * Ii[c] * Ij[c]
            A[j, i] -= w * Ii[c] * Ij[c]
            b[i] += p
            b[j] += p
        for i in range(n):
            if A[i, i] == 0:
                A[i, i] = 1.0
                b[i] = 1.0
        gains[:, c] = np.clip(np.linalg.solve(A, b), 0.5, 2.0)
    return gains


def feather_weights(mask):
    d = cv2.distanceTransform(mask.astype(np.uint8), cv2.DIST_L2, 5)
    return d


def voronoi_masks(masks, dists):
    """Assign every pixel to the image whose feather distance is greatest."""
    best = np.full(masks[0].shape, -1.0, np.float32)
    owner = np.zeros(masks[0].shape, np.int32)
    for k, d in enumerate(dists):
        upd = d > best
        best[upd] = d[upd]
        owner[upd] = k
    return [((owner == k) & (m > 0)).astype(np.uint8) for k, m in enumerate(masks)]


def multiband_blend(warped, gains, seam_masks, valid, levels):
    """Laplacian-pyramid blend with soft seam masks. Streams one image at a
    time (warped are uint16 canvases) to keep memory bounded."""
    h, w = warped[0].shape[:2]
    levels = int(min(levels, np.log2(min(h, w)) - 2))
    out_pyr = None
    wsum_pyr = None
    for k, (im16, sm, m) in enumerate(zip(warped, seam_masks, valid)):
        im = im16.astype(np.float32) * (gains[k][None, None, :].astype(np.float32) / 65535.0)
        if not m.all():
            # fill invalid pixels with blurred neighbours to avoid dark halos
            kk = max(5, (min(h, w) // 100) | 1)
            mf = m.astype(np.float32)
            num = cv2.GaussianBlur(im * mf[..., None], (0, 0), kk)
            den = cv2.GaussianBlur(mf, (0, 0), kk) + 1e-6
            im = np.where(m[..., None] > 0, im, num / den[..., None])
        wt = sm.astype(np.float32)
        gp_i, gp_w = [im], [wt]
        for _ in range(levels):
            gp_i.append(cv2.pyrDown(gp_i[-1]))
            gp_w.append(cv2.pyrDown(gp_w[-1]))
        lp = []
        for l in range(levels):
            up = cv2.pyrUp(gp_i[l + 1], dstsize=(gp_i[l].shape[1], gp_i[l].shape[0]))
            lp.append(gp_i[l] - up)
        lp.append(gp_i[-1])
        del gp_i
        gp_w = [cv2.GaussianBlur(x, (0, 0), 2.0) for x in gp_w]
        if out_pyr is None:
            out_pyr = [l_ * x[..., None] for l_, x in zip(lp, gp_w)]
            wsum_pyr = [x.copy() for x in gp_w]
        else:
            for l in range(len(lp)):
                out_pyr[l] += lp[l] * gp_w[l][..., None]
                wsum_pyr[l] += gp_w[l]
        del lp, gp_w, im
    pyr = [o / np.maximum(ws, 1e-6)[..., None] for o, ws in zip(out_pyr, wsum_pyr)]
    img = pyr[-1]
    for l in range(levels - 1, -1, -1):
        img = cv2.pyrUp(img, dstsize=(pyr[l].shape[1], pyr[l].shape[0])) + pyr[l]
    return img

# --------------------------------------------------------------------------
# Main
# --------------------------------------------------------------------------

def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("inputs", nargs="+", help="image files, globs or directories")
    ap.add_argument("-o", "--output", default="mosaic", help="output basename")
    ap.add_argument("--model", choices=["homography", "affine"], default="homography")
    ap.add_argument("--features", type=int, default=8000, help="SIFT features per image")
    ap.add_argument("--ratio", type=float, default=0.8, help="Lowe ratio test")
    ap.add_argument("--ransac-px", type=float, default=3.0, help="RANSAC threshold (px)")
    ap.add_argument("--min-inliers", type=int, default=20, help="min inliers to accept a pair")
    ap.add_argument("--max-pixels", type=float, default=60e6, help="cap on mosaic area")
    ap.add_argument("--levels", type=int, default=5, help="multi-band pyramid levels")
    ap.add_argument("--no-gain", action="store_true", help="skip exposure compensation")
    args = ap.parse_args()

    files = expand_inputs(args.inputs)
    if len(files) < 2:
        sys.exit("Need at least two images.")
    print(f"Loading {len(files)} images")
    imgs = [load_image(f) for f in files]
    masks = [valid_mask(im) for im in imgs]
    shapes = [im.shape[:2] for im in imgs]

    print("Detecting features")
    feats = detect_all(imgs, masks, args.features)
    print("Matching pairs")
    edges = build_graph(feats, args)

    # keep only the largest connected component
    n = len(imgs)
    comp = list(range(n))
    def find(a):
        while comp[a] != a:
            comp[a] = comp[comp[a]]
            a = comp[a]
        return a
    for (i, j) in edges:
        comp[find(i)] = find(j)
    roots = [find(i) for i in range(n)]
    best = max(set(roots), key=roots.count)
    keep = [i for i in range(n) if roots[i] == best]
    dropped = [files[i] for i in range(n) if i not in keep]
    if dropped:
        print("WARNING: could not connect these images (dropped):")
        for d in dropped:
            print("   ", os.path.basename(d))
        print("   try --min-inliers lower, --ratio 0.85, or --model affine")

    M, ref = initial_transforms(n, edges)
    M = refine(M, ref, edges, args.model, args.ransac_px)
    keep = [k for k in keep if M[k] is not None]

    imgs = [imgs[k] for k in keep]
    masks = [masks[k] for k in keep]
    shapes = [shapes[k] for k in keep]
    Hs = [M[k] for k in keep]
    names = [os.path.basename(files[k]) for k in keep]

    T, (W, Hh) = canvas_geometry(Hs, shapes, args.max_pixels)
    print(f"Canvas {W} x {Hh}")
    warped, wmasks = [], []
    for im, m, H in zip(imgs, masks, Hs):
        P = T @ H
        wi = cv2.warpPerspective(im, P, (W, Hh), flags=cv2.INTER_CUBIC,
                                 borderMode=cv2.BORDER_CONSTANT)
        warped.append((np.clip(wi, 0, 1) * 65535 + 0.5).astype(np.uint16))
        wmasks.append(cv2.warpPerspective(m, P, (W, Hh), flags=cv2.INTER_NEAREST))
    del imgs

    gains = np.ones((len(warped), 3))
    if not args.no_gain and len(warped) > 1:
        print("Gain compensation")
        gains = gain_compensate(warped, wmasks)
        print("  gains:", np.round(gains.mean(1), 3))

    # Seams: nearest-centre (Voronoi in feather-distance space)
    dist = [feather_weights(m) for m in wmasks]
    seams = voronoi_masks(wmasks, dist)
    del dist
    print("Blending")
    mosaic = multiband_blend(warped, gains, seams, wmasks, args.levels)
    cover = np.zeros_like(wmasks[0])
    for m_ in wmasks:
        cover |= m_
    mosaic[cover == 0] = 0
    mosaic = np.clip(mosaic, 0, 1)

    # Crop to coverage
    ys, xs = np.nonzero(cover)
    mosaic = mosaic[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    cover = cover[ys.min():ys.max() + 1, xs.min():xs.max() + 1]

    out16 = (mosaic * 65535 + 0.5).astype(np.uint16)
    tifffile.imwrite(args.output + ".tif", out16, photometric="rgb", compression="zlib")
    # 8-bit preview with a simple stretch
    lo, hi = np.percentile(mosaic[cover > 0], (0.5, 99.5))
    prev = np.clip((mosaic - lo) / max(hi - lo, 1e-6), 0, 1) ** (1 / 1.6)
    cv2.imwrite(args.output + "_preview.png", (prev[..., ::-1] * 255).astype(np.uint8))
    with open(args.output + "_transforms.json", "w") as f:
        json.dump({"model": args.model,
                   "canvas_offset_scale": T.tolist(),
                   "images": {nm: (T @ H).tolist() for nm, H in zip(names, Hs)}}, f, indent=2)
    print(f"Wrote {args.output}.tif, {args.output}_preview.png, {args.output}_transforms.json")


if __name__ == "__main__":
    main()
