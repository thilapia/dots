# `dots`

This binary is the main entrypoint of the entire dots program. Auxiliary libraries that act as modules are bound
together here.

## Container image

Publishing a [GitHub Release](https://github.com/thilapia/dots/releases) for an annotated version tag publishes one multi-platform image for Linux x86_64 and
ARM64. Pushing the tag alone runs CI. The image tag matches the Git tag, including the leading `v` and any alpha or beta
suffix. Only the stable release GitHub marks as latest updates `latest`.

After the first stable release, pull the image for your architecture with`docker pull ghcr.io/thilapia/dots:latest`. For
a specific release, replace `latest` with the Git tag.

Build locally from the workspace root with `docker build -f crates/dots/Dockerfile -t dots:local .`.
