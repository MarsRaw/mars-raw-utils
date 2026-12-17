
GPG=`command -v gpg 2>/dev/null`

if [ "x$GPG" != "x" -a -f "dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb" -a ! -f "dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb.asc" ]; then

    gpg --armor --detach-sign -u "${PKG_SIGNATURE}" dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb

    # Create detached signature
    if [ ! -f "dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb.asc" ]; then
        gpg --armor --detach-sign -u "${PKG_SIGNATURE}" dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb
        mv -f mru_${MRU_VERSION}-1_${ARCH}.deb.asc dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb.asc
    fi

    # Generate public key
    if [ ! -f dist/release/DEB-GPG-KEY-release-signing-key.asc ]; then 
        gpg --armor --export "${PKG_SIGNATURE}" > dist/release/DEB-GPG-KEY-release-signing-key.asc 
    fi

fi