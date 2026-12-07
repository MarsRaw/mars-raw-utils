#!/bin/bash

MRU_VERSION=`cargo pkgid -p mru-cli -q | cut -d \# -f 2`
. docker/config.sh

# Build debs for Debian
DOCKER_IMAGE_NAME=${VENDOR}/build_debs_${PROJECT}

docker build -t ${DOCKER_IMAGE_NAME} --build-arg MRU_VERSION=$MRU_VERSION -f docker/Dockerfile.debian . 

CONTAINER_ID=$(docker run -d ${DOCKER_IMAGE_NAME})

if [ ! -d dist/release ]; then
    mkdir -p dist/release
fi

docker cp ${CONTAINER_ID}:/mars/target/debian/mru_${MRU_VERSION}-1_amd64.deb dist/release/

docker rm -f ${CONTAINER_ID}  || true
docker rmi -f ${DOCKER_IMAGE_NAME} || true

if [ -f "dist/release/mru_${MRU_VERSION}-1_amd64.deb" -a ! -f "dist/release/mru_${MRU_VERSION}-1_amd64.deb.asc" ]; then

    gpg --armor --detach-sign -u "Kevin M. Gill <kmsmgill@gmail.com>" dist/release/mru_${MRU_VERSION}-1_amd64.deb

    # Create detached signature
    if [ ! -f "dist/release/mru_${MRU_VERSION}-1_amd64.deb.asc" ]; then
        gpg --armor --detach-sign -u "Kevin M. Gill <kmsmgill@gmail.com>" dist/release/mru_${MRU_VERSION}-1_amd64.deb
        mv -f mru_${MRU_VERSION}-1_amd64.deb.asc dist/release/mru_${MRU_VERSION}-1_amd64.deb.asc
    fi

    # Generate public key
    if [ ! -f dist/release/RPM-GPG-KEY-release-signing-key.asc ]; then 
        gpg --armor --export "Kevin M. Gill <kmsmgill@gmail.com>" > dist/release/RPM-GPG-KEY-release-signing-key.asc 
    fi

fi

