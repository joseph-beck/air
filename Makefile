## help: get info about the targets within this makefile
.PHONY: help
help:
	@echo "hpeg usage:"
	@sed -n 's/^##//p' ${MAKEFILE_LIST} | column -t -s ':' | sed -e 's/^/ /'

