"""When each scripted touch is first heard: the delay from a plan's tap to its sound's onset.

Run: python3 tools/toys/ringingrocks/onsets.py <audio.wav> <t1> [t2 ...]

For each time (s, a plan's tap), finds where the signal's short-time energy first rises well above its level
in the 30 ms before the tap, within 120 ms after it, and prints the delay in milliseconds. Standard library
only (16-bit or 32-bit float WAV, any channels; the first channel is read).
"""

import array
import math
import struct
import sys
import wave


def read(path: str) -> tuple[list[float], int]:
    with open(path, 'rb') as f:
        head = f.read(12)
        if head[:4] != b'RIFF':
            raise SystemExit('not a WAV')
        fmt = 1
        channels = 1
        rate = 48000
        bits = 16
        data = b''
        while True:
            chunk = f.read(8)
            if len(chunk) < 8:
                break
            name, size = chunk[:4], struct.unpack('<I', chunk[4:])[0]
            body = f.read(size + (size & 1))
            if name == b'fmt ':
                fmt, channels, rate = struct.unpack('<HHI', body[:8])
                bits = struct.unpack('<H', body[14:16])[0]
            elif name == b'data':
                data = body[:size]
    if fmt == 3 and bits == 32:
        a = array.array('f')
        a.frombytes(data)
        return [a[i] for i in range(0, len(a), channels)], rate
    if bits == 16:
        a = array.array('h')
        a.frombytes(data)
        return [a[i] / 32768.0 for i in range(0, len(a), channels)], rate
    with wave.open(path) as w:
        raise SystemExit(f'unread format: {w.getsampwidth() * 8} bit')


def onset(x: list[float], rate: int, t: float) -> float | None:
    win = max(1, rate // 2000)  # half a millisecond
    start = int(t * rate)
    before = x[max(0, start - int(0.03 * rate)) : start]
    floor = math.sqrt(sum(v * v for v in before) / max(1, len(before)))
    for i in range(start, min(len(x) - win, start + int(0.12 * rate)), win):
        e = math.sqrt(sum(v * v for v in x[i : i + win]) / win)
        if e > 4.0 * floor + 0.002:
            return (i - start) / rate * 1000.0
    return None


def main() -> None:
    x, rate = read(sys.argv[1])
    for s in sys.argv[2:]:
        d = onset(x, rate, float(s))
        print(f'tap at {s} s: ' + ('no onset within 120 ms' if d is None else f'heard {d:.1f} ms later'))


if __name__ == '__main__':
    main()
