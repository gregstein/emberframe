<p align="center">
  <img src="docs/ef-logo.png" width="250" alt="Emberframe logo">
</p>

<h1 align="center">Emberframe</h1>

<p align="center">
  <strong>An open-source Adobe Fireworks look-alike, rebuilt from scratch in Rust.</strong><br>
  Vector and bitmap screen design in the docked workspace Fireworks users remember.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-ff6a2b" alt="GPL-3.0 license"></a>
  <img src="https://img.shields.io/badge/Rust-1.91%2B-1b2042?logo=rust" alt="Rust 1.91 or later">
  <img src="https://img.shields.io/badge/UI-GPUI-7a5cff" alt="Built with GPUI">
  <img src="https://img.shields.io/badge/platform-Windows-2ed3b7" alt="Windows">
  <a href="https://github.com/gregstein/emberframe/stargazers"><img src="https://img.shields.io/github/stars/gregstein/emberframe?style=flat&color=ffb547" alt="GitHub stars"></a>
</p>

<p align="center">
  <a href="#get-started">Get started</a> ·
  <a href="#features">Features</a> ·
  <a href="docs/guide.md">User guide</a> ·
  <a href="https://medamineweb.com/en/emberframe/">Project page</a>
</p>

<p align="center">
  <img src="docs/screenshots/workspace.png" alt="Emberframe workspace editing a landing page design, with the tools on the left, Properties below and the panel dock on the right">
</p>

> **Created by [Med Amine Belbachir](https://medamineweb.com/)**, who started this project to bring the Fireworks workflow back as free, native software.

## Why Emberframe

Adobe stopped developing Fireworks in 2013, and many designers still miss how it mixed vector shapes, bitmap editing, states and web export in one window. Emberframe brings that way of working back as a native Rust app you can read, build and change.

It is deliberately a look-alike: the same docked layout, tool groups, panels and light gray interface, under its own name and with its own icons: the tool icons come from the MIT-licensed [Phosphor](https://phosphoricons.com) set and the rest are drawn for this project. It contains no Adobe code or artwork.

## Features

| Area | What you get |
|---|---|
| **29 tools** | Pointer, Subselection, Scale (with free rotation), Skew, Distort, Crop, Marquee, Lasso, Magic Wand, Brush, Pencil, Eraser, Blur, Rubber Stamp, Eyedropper, Paint Bucket, Line, Pen, Rectangle, Ellipse, Text, Freeform, Knife, Hotspot, Slice, Hide Slices, Show Slices, Hand, Zoom |
| **23 panels** | Optimize, History, Align, Pages, States, Layers, Styles, Color Palette, Swatches, Path, Auto Shapes, Auto Shape Properties, Document Library, Common Library, Color Mixer, Info, URL, Find, Special Characters, Image Editing, Properties, Symbol Properties, Tools |
| **Vector** | Bezier curves from the Pen and Subselection tools, Auto Shapes, Union, Intersect, Punch, Crop, Join, Split, Simplify, Expand Stroke, Inset and Outset, masks, Numeric Transform, Snap To Pixel |
| **Appearance** | Linear and radial gradients, dashed and dotted strokes, feathered edges, 16 blend modes, and live filters: Drop Shadow, Inner Shadow, Glow, Inner Glow, Inner Bevel and any color or blur filter |
| **Text** | Installed fonts, bold, italic, underline, alignment, and Convert to Paths |
| **Guides** | Ruler guides, grid snapping and smart guides while moving and drawing |
| **Bitmap** | Paint, erase, clone, flood fill, pixel selections with feather, expand, contract, border, smooth and invert, moving selected pixels, and the Filters menu: Auto Levels, Brightness/Contrast, Hue/Saturation, Blur, Blur More, Gaussian Blur, Motion Blur, Add Noise, Sharpen, Sharpen More, Unsharp Mask, Find Edges, Convert to Alpha and more |
| **Screens and animation** | Pages, layers, shared layers, states, onion skinning, symbols and a library |
| **Export** | PNG 8, PNG 24, PNG 32, JPEG, GIF and animated GIF, with Preview, 2-Up and 4-Up comparison, slices and HTML image maps |
| **Documents** | Native `.ember` files, opening and importing common image formats, Canvas Size, Image Size and Fit Canvas |

## Screenshots

**Compare export settings side by side in 4-Up**

<img src="docs/screenshots/four-up.png" alt="4-Up view comparing the original design with three PNG 8 export settings and their file sizes">

<table>
  <tr>
    <td width="72%" valign="top"><strong>The familiar menus</strong><br><br><img src="docs/screenshots/menus.png" alt="Modify menu open on the Canvas submenu"></td>
    <td width="28%" valign="top"><strong>The panel dock</strong><br><br><img src="docs/screenshots/panels.png" alt="Dock with Optimize, Layers, Color Palette, Auto Shapes and Common Library panels"></td>
  </tr>
</table>

## Get started

Download `emberframe.exe` for Windows from the [latest release](https://github.com/gregstein/emberframe/releases/latest) and run it.

To build from source, you need Rust 1.91 or later, the Visual Studio C++ tools and the Windows SDK.

```bash
git clone https://github.com/gregstein/emberframe.git
cd emberframe
cargo run --release
```

Then open [`examples/solstice-landing.ember`](examples/solstice-landing.ember) with Ctrl+O to explore the design in the screenshots. The [user guide](docs/guide.md) explains the tools and panels.

```bash
cargo test
```

## Not in this version

Emberframe is at version 0.1, so some things are still missing:

- Rotating, skewing or distorting text and symbol instances. Convert text to paths, or break a symbol apart, first.
- Effects inside saved Styles. Styles still hold fill, stroke and opacity.
- Dragging Auto Shapes and library items onto the canvas. Click them to insert.
- Blend modes for whole layers, and JPEG Selective quality and Smoothing, which appear greyed out.
- Layers inside Fireworks PNG files. Only the flat image is read.
- macOS and Linux builds.

Issues and pull requests are welcome, especially for the items above.

## Creator

**Med Amine Belbachir** created Emberframe.

- Website: [medamineweb.com](https://medamineweb.com/)
- Project page: [medamineweb.com/en/emberframe](https://medamineweb.com/en/emberframe/)
- GitHub: [@gregstein](https://github.com/gregstein)

If Emberframe is useful or brings back good memories, a star helps other Fireworks fans find it.

## Legal

Emberframe is an independent project. It is not affiliated with, endorsed by or sponsored by Adobe Inc. Adobe and Fireworks are either registered trademarks or trademarks of Adobe in the United States and/or other countries, and are used here only to describe what this project resembles.

Copyright © 2026 Med Amine Belbachir. Emberframe is free software under the [GNU General Public License v3.0 or later](LICENSE), with the additional terms in [NOTICE](NOTICE):

- Anyone may use, study, share and change the code, but every copy and every modified version must stay under the GPL with its source available. Nobody can take the code private or relicense it as their own.
- The author credit must stay: forks have to keep the copyright notice and show "Based on Emberframe by Med Amine Belbachir".
- The name "Emberframe" and its logo are not covered by the license. A modified version must ship under its own name and icon; see [TRADEMARKS.md](TRADEMARKS.md).

The Phosphor tool icons are MIT-licensed; see [src/icons/PHOSPHOR-LICENSE.txt](src/icons/PHOSPHOR-LICENSE.txt).
