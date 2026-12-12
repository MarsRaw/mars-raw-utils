#!/bin/bash

# Dockerized build method for Fedora rpms
MRU_VERSION=`cargo pkgid -p mru-cli -q | cut -d \# -f 2`
. docker/config.sh

ARCH=`uname -m`

# Build RPMS for Fedora
DOCKER_IMAGE_NAME=${VENDOR}/build_rpms_${PROJECT}

# The actual build process
docker build -t ${DOCKER_IMAGE_NAME} --build-arg MRU_VERSION=$MRU_VERSION --build-arg ARCH=${ARCH} -f docker/Dockerfile.fedora . 

CONTAINER_ID=$(docker run -d ${DOCKER_IMAGE_NAME})


if [ ! -d dist/release ]; then
    mkdir -p dist/release
fi

# Copy the built RPM to the dist location
docker cp ${CONTAINER_ID}:/build/target/generate-rpm/mru-${MRU_VERSION}-1.${ARCH}.rpm dist/release/

# Cleanup the container artifacts
docker rm -f ${CONTAINER_ID}  || true
docker rmi -f ${DOCKER_IMAGE_NAME} || true

# Sign the package and produce a public key

GPG=`command -v gpg 2>/dev/null`
RPMSIGN=`command -v rpmsign 2>/dev/null`

if [ "x$GPG" != "x" -a "x$RPMSIGN" != "x" -a -f "dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm" ]; then 
    echo Applying GPG key to RPM package...
    rpmsign --addsign dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm
    
    # Create detached signature
    if [ ! -f "dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm.asc" ]; then
        gpg --armor --detach-sign -u "Kevin M. Gill <kmsmgill@gmail.com>" dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm
    fi

    # Verify signature against package
    gpg --verify dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm.asc dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm

    # Verify RPM likes the signature
    rpm -K dist/release/mru-${MRU_VERSION}-1.${ARCH}.rpm

    # Generate public key
    if [ ! -f dist/release/RPM-GPG-KEY-release-signing-key.asc ]; then 
        gpg --armor --export "Kevin M. Gill <kmsmgill@gmail.com>" > dist/release/RPM-GPG-KEY-release-signing-key.asc 
        if [ $? -ne 0 ]; then
            echo Export of public key unsuccessful. Check for empty key file
        fi
    fi
fi
