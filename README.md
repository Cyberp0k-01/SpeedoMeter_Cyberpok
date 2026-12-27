# SpeedoMeter_Cyberpok for PengVIn
## Credits & Acknowledgments

This project builds upon an earlier speedometer implementation by [StrawberryEggRoll](https://github.com/StrawberryEggRoll) and was adapted/refactored with the help of Claude.

A native [PengVIn](https://app.radicle.xyz/nodes/seed.radicle.garden/rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b) mod for the steely wheely automobiley (the car game): an analog speedometer in the bottom-right corner while you drive.

- Racing-style rev dial, gear and large digital speed (gear and revs are estimated), **mph or km/h**
- Hidden on foot, in the first-person car view, while the pause menu or phone is open, and on loading screens
- **F6** turns it on and off (rebindable)

![preview](Documents/preview.png)

What's new: see [CHANGELOG.md](CHANGELOG.md).

## Download

Get `speedometer_cyberpok-<version>.zip` from [Releases](../../releases).

## Requirements

- PengVIn from the **unstable** channel (the one with mod support): 00ca019 or newer, mod ABI v1. Tested on v0.3.0 (e67b305).
- Linux x86_64

## Install

1. Close the game.
2. Extract the zip into `~/.local/share/PengVIn/mods/`. Make the `mods` folder if it's missing.
3. Check that `~/.local/share/PengVIn/mods/speedometer_cyberpok/mod.toml` exists.
4. Start the game and get in a car.


## Settings

Pause → PengVIn → Mods → SpeedoMeter_Cyberpok:

| | |
|---|---|
| Show speedometer | on / off |
| Units | mph / km/h |
| Hotkey | **Toggle speedometer**, default **F6** |

## Uninstall

Delete the `speedometer_cyberpok` folder.

## Building

```sh
cargo build --release   # target/release/libspeedometer_cyberpok.so
```

Put `libspeedometer_cyberpok.so` next to `mod.toml` in a folder named `speedometer_cyberpok`. `vendor/pengvin-mod` is a copy of PengVIn's mod library (ABI v1).

## License

GPL-3.0-or-later (see `LICENSE`), because it includes PengVIn's mod library. Not affiliated with the game's makers or PengVIn.

![preview2](Documents/screenshot2.png)