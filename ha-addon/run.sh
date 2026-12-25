#!/bin/sh
set -eu

options=/data/options.json
if [ ! -r "$options" ]; then
    echo "Home Assistant options file is missing: $options" >&2
    exit 1
fi

export MQTTBROKER="$(jq -er '.mqtt_broker' "$options")"

tellstick_device="$(jq -er '.device' "$options")"
if [ ! -e /dev/tellstickDuo ] && [ "$tellstick_device" != /dev/tellstickDuo ]; then
    if [ ! -e "$tellstick_device" ]; then
        echo "Configured TellStick device does not exist: $tellstick_device" >&2
        exit 1
    fi
    ln -s "$tellstick_device" /dev/tellstickDuo
fi

mqtt_credentials="$(jq -er '.mqtt_credentials // ""' "$options")"
if [ -n "$mqtt_credentials" ]; then
    export MQTTCREDENTIALS="$mqtt_credentials"
else
    unset MQTTCREDENTIALS
fi

exec /usr/local/bin/teller
