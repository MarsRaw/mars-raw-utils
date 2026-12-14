#!/bin/bash

MRU_VERSION=`cargo pkgid -p mru-cli -q | cut -d \# -f 2`
. dist/config.sh

ARCH=x86_64
if [ $# -eq 1 ]; then
    ARCH=$1
fi

if [ ! -f docker/Dockerfile.${ARCH} ]; then 
    echo No Dockerfile found for architecture $ARCH
    exit 1
fi


# Build debs for Debian
DOCKER_IMAGE_NAME=${VENDOR}/build_${ARCH}_${PROJECT}

docker build -t ${DOCKER_IMAGE_NAME} --build-arg MRU_VERSION=$MRU_VERSION  --build-arg ARCH=$ARCH -f docker/Dockerfile.${ARCH} . 

CONTAINER_ID=$(docker run -d ${DOCKER_IMAGE_NAME})

if [ ! -d dist/release ]; then
    mkdir -p dist/release
fi

docker cp ${CONTAINER_ID}:/mars/target/debian/mru_${MRU_VERSION}-1_${ARCH}.deb dist/release/
docker cp ${CONTAINER_ID}:/mars/target/generate-rpm/mru-${MRU_VERSION}-1.${ARCH}.rpm dist/release/

docker rm -f ${CONTAINER_ID}  || true
docker rmi -f ${DOCKER_IMAGE_NAME} || true

. dist/signdeb.sh
. dist/signrpm.sh


