#!/usr/bin/env python3
"""Generate the website favicon and desktop package icon from the source artwork."""

import argparse
from math import hypot
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
ICONS = (("favicon.png", 192), ("icon-512.png", 512))
BACKGROUND = 0x191919FF


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "source",
        nargs="?",
        type=Path,
        default=ROOT / "web/src/images/icons/icon.svg",
        help="source image, such as an SVG or a transparent PNG",
    )
    parser.add_argument(
        "--output-dir",
        type=Path,
        default=ROOT / "web/public/images",
        help="output directory (default: web/public/images)",
    )
    args = parser.parse_args()

    try:
        import gi

        gi.require_version("GdkPixbuf", "2.0")
        from gi.repository import GdkPixbuf, GLib
    except (ImportError, ValueError):
        parser.exit(1, "Icon generation requires PyGObject and GdkPixbuf 2.0.\n")

    try:
        source = GdkPixbuf.Pixbuf.new_from_file(str(args.source)).apply_embedded_orientation()
        width, height = source.get_width(), source.get_height()
        args.output_dir.mkdir(parents=True, exist_ok=True)

        with TemporaryDirectory(dir=args.output_dir) as staging_dir:
            staging = Path(staging_dir)
            for filename, size in ICONS:
                scale = (
                    (size * 0.8 - 2) / hypot(width, height)
                    if size == 512
                    else (size * 0.7) / max(width, height)
                )
                scaled_width = max(1, int(width * scale))
                scaled_height = max(1, int(height * scale))
                left = (size - scaled_width) // 2
                top = (size - scaled_height) // 2

                icon = GdkPixbuf.Pixbuf.new(GdkPixbuf.Colorspace.RGB, False, 8, size, size)
                icon.fill(BACKGROUND)
                source.composite(
                    icon,
                    left,
                    top,
                    scaled_width,
                    scaled_height,
                    left,
                    top,
                    scaled_width / width,
                    scaled_height / height,
                    GdkPixbuf.InterpType.HYPER,
                    255,
                )
                icon.savev(str(staging / filename), "png", [], [])

            for filename, _ in ICONS:
                destination = args.output_dir / filename
                (staging / filename).replace(destination)
                print(destination)
    except (GLib.Error, OSError) as error:
        parser.exit(1, f"Could not generate icons from {args.source}: {error}\n")


if __name__ == "__main__":
    main()
