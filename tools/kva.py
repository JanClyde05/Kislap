"""The recordings of the voice, packed and unpacked: the format `.kva`.

A recording of the voice is one channel of sixteen-bit samples. Packed, each sample takes
four bits: how far it is from the one before, in steps that grow where the sound moves fast
and shrink where it is still (the way of IMA ADPCM). `crates/kislap-app/src/voice.rs` has
the other half: it unpacks what `packed` makes, and a test there holds the two together.

`unpacked` is the same unpacking in Python, so that what is listened to when the voice is
checked (`tools/check_voice.py`) is the recording that is in the application, and not the
plain one it was made from.
"""

import struct

# How large a step is, for each of the 89 places the packing can stand at.
STEPS = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408,
    449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066,
    2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630,
    9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794,
    32767,
]
# How far the place moves after each code: down after a small step, up after a large one.
MOVES = [-1, -1, -1, -1, 2, 4, 6, 8]


def step_of(code, step):
    """How far a code moves the sample, with this size of step."""
    change = step >> 3
    size = step
    for bit in (4, 2, 1):
        if code & bit:
            change += size
        size >>= 1
    return -change if code & 8 else change


def packed(rate, samples):
    """Samples at four bits each: see voice.rs for the other half of this."""
    out = bytearray(b"KVA1")
    out += struct.pack("<IIhBB", rate, len(samples), samples[0], 0, 0)
    sample = samples[0]
    index = 0
    codes = []
    for target in samples[1:]:
        step = STEPS[index]
        difference = target - sample
        code = 0
        if difference < 0:
            code = 8
            difference = -difference
        size = step
        change = step >> 3
        for bit in (4, 2, 1):
            if difference >= size:
                code |= bit
                difference -= size
                change += size
            size >>= 1
        sample = sample - change if code & 8 else sample + change
        sample = max(-32768, min(32767, sample))
        index = max(0, min(88, index + MOVES[code & 7]))
        codes.append(code)
    if len(codes) % 2:
        codes.append(0)
    out += bytes(low | (high << 4) for low, high in zip(codes[0::2], codes[1::2]))
    return bytes(out)


def unpacked(data):
    """What a packed recording holds: how many samples a second, and the samples."""
    if data[:4] != b"KVA1":
        raise ValueError("not a recording of the voice: it does not begin with KVA1")
    rate, count, first, _, _ = struct.unpack_from("<IIhBB", data, 4)
    samples = [first]
    sample = first
    index = max(0, min(88, data[14]))
    for byte in data[16:]:
        for code in (byte & 15, byte >> 4):
            if len(samples) >= count:
                break
            sample = max(-32768, min(32767, sample + step_of(code, STEPS[index])))
            index = max(0, min(88, index + MOVES[code & 7]))
            samples.append(sample)
    if len(samples) != count:
        raise ValueError(f"the recording says it has {count} samples and holds {len(samples)}")
    return rate, samples
