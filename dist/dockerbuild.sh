#!/bin/bash
# dockerbuild.sh - Builds a Docker image for a reference Mars Raw Utils environment

MRU_VERSION=`cargo pkgid -p mru-cli -q | cut -d \# -f 2`
. dist/config.sh


docker build -t ${VENDOR}/${PROJECT}:${MRU_VERSION} -t ${VENDOR}/${PROJECT}:latest -f docker/Dockerfile .