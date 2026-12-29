#!/usr/bin/env bash
# Render the README montage directly from the software renderer.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --locked --example frames
target/release/examples/frames 27 10 jellyfish shark clownfish whale bloom rays colony curl |
    ffmpeg -hide_banner -loglevel error -f rawvideo -pixel_format rgb24 \
      -video_size 320x144 -framerate 10 -i - -filter_complex \
      'scale=400:240:flags=lanczos,setsar=1,split[a][b];[a]palettegen=max_colors=128:stats_mode=full[p];[b][p]paletteuse=dither=none:diff_mode=rectangle' \
      -loop 0 -y media/ocean.gif
