# SPDX-License-Identifier: MPL-2.0
# Copyright (C) 2026 ddavef/KinteLiX bronze-monkey

"""Hands every payload a caller can send to the installed wheel.

    python tests/payloads/check.py

Most of them make no sense as a request, so being refused is fine. Not being
understood is what fails.
"""

from __future__ import annotations

from collections.abc import Callable
from typing import Any

import payloads

from bronze_monkey import (
    BMEnginePy,
    DeviceType,
    Error,
    HandshakerPy,
    InvalidArgumentError,
    InvalidPayloadError,
    PanickedError,
    build_wire,
    inspect_wire,
    set_log_level,
)

NOT_UNDERSTOOD = (InvalidArgumentError, InvalidPayloadError, PanickedError)


def engine() -> BMEnginePy:
    return BMEnginePy(
        {"device_id": "a", "device_name": "a", "device_type": DeviceType.Native}
    )


def understood(name: str, samples: list[Any], call: Callable[[Any], object]) -> int:
    failed = 0
    for sample in samples:
        try:
            call(sample)
        except NOT_UNDERSTOOD as e:
            failed += 1
            print(f"{name}: {e}\n    {sample}")
        except Error:
            pass
    print(f"{name}: {len(samples) - failed} of {len(samples)} understood")
    return failed


def main() -> int:
    wire = [view for view in payloads.WireView if view["type"] == "Handshake"]
    for view in wire:
        assert inspect_wire(build_wire(view)) == view
    return sum(
        [
            understood("DeviceCore", payloads.DeviceCore, BMEnginePy),
            understood("EngineConfig", payloads.EngineConfig, lambda c: engine().configure(c)),
            understood("Arrival", payloads.Arrival, lambda a: engine().process_incoming(b"", a)),
            understood("Command", payloads.Command, lambda c: engine().emit(c)),
            understood("WireView", payloads.WireView, build_wire),
            understood("LinkRole", payloads.LinkRole, HandshakerPy),
            understood("LogLevel", payloads.LogLevel, set_log_level),
        ]
    )


if __name__ == "__main__":
    raise SystemExit(1 if main() else 0)
