#!/bin/bash

MRU_VERSION=`cargo pkgid -p mru-cli -q | cut -d \# -f 2`
. docker/config.sh

ARCH=`uname -m`

# Build debs for Debian
DOCKER_IMAGE_NAME=${VENDOR}/build_debs_${PROJECT}

docker build -t ${DOCKER_IMAGE_NAME} --build-arg MRU_VERSION=$MRU_VERSION  --build-arg ARCH=$ARCH -f docker/Dockerfile.debian . 

CONTAINER_ID=$(docker run -d ${DOCKER_IMAGE_NAME})

if [ ! -d dist/release ]; then
    mkdir -p dist/release
fi

docker cp ${CONTAINER_ID}:/mars/target/debian/mru_${MRU_VERSION}-1_${ARCH}.deb dist/release/

docker rm -f ${CONTAINER_ID}  || true
docker rmi -f ${DOCKER_IMAGE_NAME} || true

if [ command -v gpg  >/dev/null 2>&1 && -f "dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb" && ! -f "dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb.asc" ]; then

    gpg --armor --detach-sign -u "Kevin M. Gill <kmsmgill@gmail.com>" dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb

    # Create detached signature
    if [ ! -f "dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb.asc" ]; then
        gpg --armor --detach-sign -u "Kevin M. Gill <kmsmgill@gmail.com>" dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb
        mv -f mru_${MRU_VERSION}-1_${ARCH}.deb.asc dist/release/mru_${MRU_VERSION}-1_${ARCH}.deb.asc
    fi

    # Generate public key
    if [ ! -f dist/release/DEB-GPG-KEY-release-signing-key.asc ]; then 
        gpg --armor --export "Kevin M. Gill <kmsmgill@gmail.com>" > dist/release/DEB-GPG-KEY-release-signing-key.asc 
    fi

fi

