## Support for TellstickDuo

### Background
10 years ago I got a telldus tellstickDuo, however the stock firmware is no longer maintained and does not build on recent linux distros.

This project aims to support hardware I have on my site, Nexa swiches and Oregon temperature humidity sensors.

## Install
```
copy resources/10-telldus.rules to /etc/udev/rules.d/
cargo build --release
strip ./target/release/teller
cp ./target/release/teller  ~/bin
```
