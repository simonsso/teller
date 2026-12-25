## Support for TellstickDuo

### Background
10 years ago I got a telldus tellstickDuo, however the stock firmware is no longer maintained and does not build on recent linux distros.

This project aims to support hardware I have on my site, Nexa swiches and Oregon temperature humidity sensors.

## Install
```
copy resources/10-telldus.rules to /etc/udev/rules.d/
cargo install --path . --root $HOME
```

## MQTT configuration

The MQTT broker defaults to `127.0.0.1:1883`. Override it with `--mqtt-broker`
or the `MQTTBROKER` environment variable. Set `--mqtt-credentials` or
`MQTTCREDENTIALS` to `user:password` when the broker requires authentication.

When running the Debian systemd service, set non-secret environment variables
such as `MQTTBROKER=broker:1883` in `/etc/default/teller`. Put
`MQTTCREDENTIALS=user:password` in `/etc/teller/credentials`; make the file
root-owned and readable only by root (`chmod 600`). Enable the service with
`systemctl enable --now teller`. If the MQTT connection fails, Teller exits
with an error and systemd restarts it after five seconds. The package provides
both files with commented-out examples.

