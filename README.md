# Grand Bird Learning - Papercraft

> [!IMPORTANT]
> **Not distributed in Vietnam.** This software is not offered to people in Vietnam. Please do not download, use or share it there. The browser version is closed for Vietnamese addresses.
>
> **Không phát hành tại Việt Nam.** Phần mềm này không dành cho người dùng ở Việt Nam. Vui lòng không tải về, không sử dụng và không chia sẻ tại Việt Nam.

Interactive learning software about real birds of Vietnam and six other countries, in a small, cute papercraft world. Walk quietly, listen, take a photo and say the name. Free, no ads, no account. English and Vietnamese.

**[Open in the browser](https://pureeye.art/learn/grand-bird-learning)** · **[About the software](https://pureeye.art/software/grand-bird-learning)** · **[Download](https://github.com/PureEye108/grand-bird-learning/releases/latest)**

![A white-throated kingfisher on a branch](docs/cover.webp)

A friend lends you an old camera. You start in Vietnam: Son Tra, the beach and river of Da Nang, and the mountain forest of Bach Ma. Then you travel: the marsh of Keoladeo (India), Lake Nakuru (Kenya), the cloud forest of Monteverde (Costa Rica), the cliffs of the Isle of May (Scotland), snowy Kushiro (Japan) and the Daintree rainforest (Australia). There are 60 birds and animals, and each one lives only where it really lives: the sandpiper at the water, the rock thrush on rocks, the laughingthrush in the forest. Month and hour count, too.

| Nine places | Lake Nakuru in Kenya |
|---|---|
| ![Places](docs/places.webp) | ![Kenya](docs/kenya.webp) |
| **The road above the sea** | **What is its name?** |
| ![The road](docs/road.webp) | ![Choosing the name](docs/name.webp) |
| **Where birds live** | **The map** |
| ![Habitats](docs/habitats.webp) | ![Map](docs/map.webp) |
| **The field book** | **On a phone** |
| ![Field book](docs/book.webp) | ![Buttons for two thumbs](docs/phone.webp) |
| **The camera and its settings** | **Binoculars** |
| ![Camera](docs/camera.webp) | ![Binoculars](docs/binoculars.webp) |

## What is inside

- 25 missions, a bird school with three lessons: know the birds, nature and ethics, how a camera works.
- Son Tra is the real map of the mountain, ten times smaller: coast, hills, streams, main roads and 14 named places. Red points show the way to the mission. The other places are made-up land with the real habitats.
- Walk, run, jump, crouch or crawl. Lower means you can come nearer.
- Autopilot: on a scooter or jeep, open the map and click on a place.
- Very wide binoculars: yellow rings show where birds sit, the wheel brings them near.
- A better photo of the same bird pays again.
- Scooter, jeep, bicycle, big map and mini map. Stop, and you can take photos from the seat.
- After the camera lesson: your own shutter, aperture and ISO. Birds in flight need a fast shutter.
- Real photo, habitat, food and months for every bird, and a real call for most, always with the name of the author.

## Keys

| | Computer | Phone, held sideways |
|---|---|---|
| Walk, drive | W A S D, R or Shift runs | left thumb |
| Jump | Space | round button with an arrow |
| Turn | mouse | right thumb |
| Walk, run, crouch, crawl | 1 R 2 3 | four figures |
| Camera, photo | hold right mouse, left mouse | round buttons |
| Binoculars | F, wheel for wide or near | round button, + and - |
| Get on, pick up, go in | E | touch the sign |
| Map, missions, field book | M, J, Tab | touch the small map or the mission card |
| Music, sounds | N, K | buttons at the top |

## Downloads

| For | File |
|---|---|
| Windows 10 and 11 | [Grand-Bird-Learning-Windows.zip](https://github.com/PureEye108/grand-bird-learning/releases/latest/download/Grand-Bird-Learning-Windows.zip). Unpack, double-click. If a blue warning appears: More info, Run anyway. |
| Mac, Intel and Apple chip | [Grand-Bird-Learning-Mac.zip](https://github.com/PureEye108/grand-bird-learning/releases/latest/download/Grand-Bird-Learning-Mac.zip). Not signed: the first time, open System Settings, Privacy & Security, and press Open Anyway. |
| Linux | [x64](https://github.com/PureEye108/grand-bird-learning/releases/latest/download/Grand-Bird-Learning-Linux-x64.tar.gz), [ARM64](https://github.com/PureEye108/grand-bird-learning/releases/latest/download/Grand-Bird-Learning-Linux-arm64.tar.gz) |
| Android 7 and newer | [Grand-Bird-Learning-Android.apk](https://github.com/PureEye108/grand-bird-learning/releases/latest/download/Grand-Bird-Learning-Android.apk). Open the file on the phone and allow the installation. It is not from Google Play, so Android asks. |
| iPhone, iPad | Easiest: open [this page](https://pureeye.art/learn/grand-bird-learning) in Safari, then "Add to Home Screen". For people who sign apps themselves: [Grand-Bird-Learning-iPhone-unsigned.ipa](https://github.com/PureEye108/grand-bird-learning/releases/latest/download/Grand-Bird-Learning-iPhone-unsigned.ipa). It cannot be installed without an Apple developer signature. |

## How it is made

Rust with [macroquad](https://github.com/not-fl3/macroquad) and its own small renderer. Birds, people, plants and places are built by code (`bird.rs`, `species.rs`, `world.rs`, `place.rs`). Which bird lives where, and in which month: `data.rs` and `hab.rs`, from GBIF records and published lists (see `CREDITS.txt`).

- Run: `cargo run --release`
- Test: `cargo run --release -- rounds 12` lets the computer walk and take photos in all places; `-- checks` drives every road and tests light and shutter.
- Browser: `rustup target add wasm32-unknown-unknown`, then `./webmake.sh site` and open the folder with a small web server.
- Music: the flute recordings are not open and not in this repository. A build from this source has bird calls and nature sounds, but no music.

The school, its teacher, the rubbish and the wire traps are invented for the story. The bird facts are not.

Made by Phùng Quang Hưng with the help of AI (Claude). Code: MIT. Map data in `assets/map`: © OpenStreetMap contributors, ODbL (made by `tools/sontra_map.py`). Photos, calls, letters, music: see `CREDITS.txt`.
