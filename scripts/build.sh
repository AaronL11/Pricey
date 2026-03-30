#!/bin/bash
set -e
MIX_ENV=prod && mix assets.deploy && echo 'Y' | MIX_ENV=prod mix release --overwrite