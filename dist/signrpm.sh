GPG=`command -v gpg 2>/dev/null`
RPMSIGN=`command -v rpmsign 2>/dev/null`

if [ "x$GPG" != "x" -a "x$RPMSIGN" != "x" -a -f "dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm" ]; then 
    echo Applying GPG key to RPM package...
    
    rpmsign --addsign dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm
    
    # Create detached signature
    if [ ! -f "dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm.asc" ]; then
        gpg --armor --detach-sign -u "${PKG_SIGNATURE}" dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm
    fi

    # Verify signature against package
    gpg --verify dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm.asc dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm

    # Verify RPM likes the signature
    rpm -K dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm

    # Generate public key
    if [ ! -f dist/release/RPM-GPG-KEY-release-signing-key.asc ]; then 
        gpg --armor --export "${PKG_SIGNATURE}" > dist/release/RPM-GPG-KEY-release-signing-key.asc 
        if [ $? -ne 0 ]; then
            echo Export of public key unsuccessful. Check for empty key file
        fi
    fi
fi