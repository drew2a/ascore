# The ascore image: the static Linux binary of a release and nothing else.
# The release workflow builds it. The build context is a directory that holds
# the binary of each architecture as <architecture>/ascore, for example
# amd64/ascore.
FROM scratch
ARG TARGETARCH
# Ties the package on ghcr.io to this repository.
LABEL org.opencontainers.image.source=https://github.com/drew2a/ascore
COPY --chmod=755 ${TARGETARCH}/ascore /ascore
ENTRYPOINT ["/ascore"]
