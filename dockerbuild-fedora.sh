#!/bin/bash

# Dockerized build method for Fedora rpms
MRU_VERSION=`cargo pkgid -p mru-cli -q | cut -d \# -f 2`
. docker/config.sh

# Build RPMS for Fedora
DOCKER_IMAGE_NAME=${VENDOR}/build_rpms_${PROJECT}

# The actual build process
docker build -t ${DOCKER_IMAGE_NAME} --build-arg MRU_VERSION=$MRU_VERSION -f docker/Dockerfile.fedora . 

CONTAINER_ID=$(docker run -d ${DOCKER_IMAGE_NAME})

if [ ! -d dist/release ]; then
    mkdir -p dist/release
fi

# Copy the built RPM to the dist location
docker cp ${CONTAINER_ID}:/build/target/generate-rpm/mru-${MRU_VERSION}-1.x86_64.rpm dist/release/

# Cleanup the container artifacts
docker rm -f ${CONTAINER_ID}  || true
docker rmi -f ${DOCKER_IMAGE_NAME} || true

# Sign the package and produce a public key
if [ -f "dist/release/mru-${MRU_VERSION}-1.x86_64.rpm" ]; then 
    echo Applying GPG key to RPM package...
    rpmsign --addsign dist/release/mru-${MRU_VERSION}-1.x86_64.rpm
    
    # Create detached signature
    if [ ! -f "dist/release/mru-${MRU_VERSION}-1.x86_64.rpm.asc" ]; then
        gpg --armor --detach-sign -u "Kevin M. Gill <kmsmgill@gmail.com>" dist/release/mru-${MRU_VERSION}-1.x86_64.rpm
        mv mru-${MRU_VERSION}-1.x86_64.rpm.asc dist/release/mru-${MRU_VERSION}-1.x86_64.rpm.asc
    fi

    # Verify signature against package
    gpg --verify dist/release/mru-${MRU_VERSION}-1.x86_64.rpm.asc dist/release/mru-${MRU_VERSION}-1.x86_64.rpm

    # Verify RPM likes the signature
    rpm -K dist/release/mru-${MRU_VERSION}-1.x86_64.rpm

    # Generate public key
    if [ ! -f dist/release/RPM-GPG-KEY-release-signing-key.asc ]; then 
        gpg --armor --export "Kevin M. Gill <kmsmgill@gmail.com>" > dist/release/RPM-GPG-KEY-release-signing-key.asc 
    fi
fi
