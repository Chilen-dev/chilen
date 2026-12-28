<h1 align="center">Chilen</h1>

<div align="center">
  
  ![](https://img.shields.io/github/last-commit/tpaau/chilen?&style=for-the-badge&color=FFFFFF&logo=git&logoColor=C9C9C9&labelColor=252525)
  ![](https://img.shields.io/github/repo-size/tpaau/chilen?&style=for-the-badge&color=FFFFFF&logo=git&logoColor=C9C9C9&labelColor=252525)
  [![](https://img.shields.io/badge/Chilen-Discord-blue?&style=for-the-badge&color=FFFFFF&logo=discord&logoColor=C9C9C9&labelColor=252525)](https://discord.gg/G5evAaezC)
</div>

Fully offline, blazingly fast music player for your library. Built from the
ground-up in Rust with native support for Linux, macOS and Windows.[^1]

![A screenshot of Chilen](https://github.com/tpaau/chilen/blob/main/showcase/chilen-screenshot.jpg)


## Table of contents
- [Installation](#installation)
- [Documentation](#documentation)
- [Inspiration](#inspiration)
- [Contributing](#contributing)

<a name="installation"></a>
## Installation
Chilen is available to download on the [official website](https://chilen.dev#download).

If it's not available for your Linux distro, you can package it yourself, and I'll happily list it on the website.


## Building from source
Please refer to the
[build guide](https://github.com/tpaau/chilen/blob/main/CONTRIBUTING.md#building).


<a name="documentation"></a>
## Documentation

[`chilen_backend`](https://github.com/Chilen-dev/backend) - The thing that manages the music library and audio playback, can be reused with different frontends (there may be a mobile port of Chilen someday maybe!!)

Other projects related to Chilen:
- [Iced MD3](https://github.com/ColdMaterial/iced_md3) - Implementation of the Material Design 3 system for [Iced](https://iced.rs/)
- [`lrc_rs`](https://github.com/tpaau/lrc_rs) - Robust crate for working with synced lyrics content in the LRC format with support for the A2 extension
- [`m3u8_rs`](https://github.com/tpaau/m3u8_rs) - Crate for working with M3U8 playlist files

Also see the [homepage](https://tpaau.github.io/chilen/).


<a name="inspiration"></a>
## Inspiration
- [Auxio](https://github.com/OxygenCobalt/Auxio): Music player that just works
- [Chocola](https://github.com/sosauce/Chocola): Extremely cute and very materially-expressive music player
- [Mornye](https://mornye.com/): Music downloader and player


<a name="contributing"></a>
## Contributing
See [CONTRIBUTING](https://github.com/tpaau/chilen/blob/main/CONTRIBUTING.md).

---

[^1]: Chilen is tested on Linux. Windows support is in progress. Other systems are untested.
