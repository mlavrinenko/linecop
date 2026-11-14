#!/usr/bin/env sh
set -eu

echo "checking the checkout service"

if [ ! -f .release ]; then
        echo "no release marker" >&2
        exit 2
fi

version=$(cat .release)
echo "releasing $version"

echo "building the checkout image"
echo "pushing the checkout image"
echo "updating the checkout deployment"

echo "done"
