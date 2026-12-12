#!/usr/bin/env python3
"""Verify independently generated Rust calibration against bounded retail x86.

Requires the exact user's local files and unicorn==2.1.4. Nothing is exported
from the binary/table. Only pass counts, source hashes and method go to receipt.
The Rust report is optional local derived data, not an embedded/default profile.
"""
import argparse
import hashlib
import json
from pathlib import Path
import struct
from read_animation_context import Bytes, resources

EXE_SHA = '73d7f9744b5b1a9482b3909950cdf3fe34119fe13d023b031e9c6739a60f18a2'
SPEC_SHA = '8a1fca1e55929ad4bbb59efc4938e5acfc0757440f68995302313cf7531e25e7'
FIELDS = {'throttle_force':0x250, 'brake_force':0x26c,
          'drive_target':0x260, 'brake_target':0x27c,
          'drive_rise':0x264, 'drive_return':0x268,
          'brake_rise':0x280, 'brake_return':0x284,
          'steer_rise':0x2a0, 'steer_return':0x2a4,
          'steer_rise_ticks':0x2a8, 'steer_return_ticks':0x2ac}


def verify(exe, spec, report):
    if hashlib.sha256(exe).hexdigest() != EXE_SHA or hashlib.sha256(spec).hexdigest() != SPEC_SHA:
        raise ValueError('Unsupported reference hashes; no address/format guessing')
    from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE, __version__
    from unicorn.x86_const import UC_X86_REG_ECX, UC_X86_REG_EDX, UC_X86_REG_ESI, UC_X86_REG_EBP, UC_X86_REG_ESP
    if __version__ != '2.1.4':
        raise ValueError('Use pinned unicorn==2.1.4 for this optional oracle')
    rows = resources(spec)
    expected_keys = {(i, r) for i in range(1, 16) for r in [50, 75, 145, 200]}
    cases = report['cases']
    if report['schema_version'] != 1 or len(cases) != 60 or {(c['spec_id'], c['rider_value']) for c in cases} != expected_keys:
        raise ValueError('Expected all15numbered specs and four explicit synthetic rider values')
    b = Bytes(exe)
    pe = b.u32(60)
    base = b.u32(pe + 52)
    uc = Uc(UC_ARCH_X86, UC_MODE_32)
    uc.mem_map(base, 0x100000)
    sections = pe + 24 + b.u16(pe + 20)
    for p in range(sections, sections + b.u16(pe + 6) * 40, 40):
        uc.mem_write(base + b.u32(p + 12), b.take(b.u32(p + 20), b.u32(p + 16)))
    uc.mem_map(0x1000000, 0x20000)
    actor, payload, stack = 0x1001000, 0x1002000, 0x1010000
    observed = {}

    def signed(value):
        return struct.unpack('<i', struct.pack('<I', value & 0xffffffff))[0]

    def hook(machine, address, size, data):
        # Observe native registers immediately after the original mass/weight
        # calculations; do not replace any arithmetic or policy instructions.
        if address == 0x405f22:
            observed['native_mass'] = signed(machine.reg_read(UC_X86_REG_EBP))
        elif address == 0x405fc8:
            observed['effective_weight'] = signed(machine.reg_read(UC_X86_REG_ESI))
    uc.hook_add(UC_HOOK_CODE, hook)
    comparisons = 0
    for case in cases:
        uc.mem_write(0x1000000, bytes(0x20000))
        raw = rows['SPEC', case['spec_id']]
        if len(raw) != 356:
            raise ValueError('Unexpected supported SPEC record size')
        uc.mem_write(payload, raw)
        # Pre-populate only the normal resource-cache pointer: no loader calls,
        # media loading, copied reference implementation, or arithmetic stubs.
        index = case['spec_id'] - 1
        uc.mem_write(0x47ea40 + index * 4, struct.pack('<I', payload))
        uc.mem_write(stack + 4, struct.pack('<I', index))
        uc.reg_write(UC_X86_REG_ESP, stack)
        uc.reg_write(UC_X86_REG_ECX, actor)
        uc.reg_write(UC_X86_REG_EDX, case['rider_value'])
        observed.clear()
        uc.emu_start(0x405ea0, 0x406069, count=1000)
        observed.update({name:struct.unpack('<i', uc.mem_read(actor + offset, 4))[0]
                         for name, offset in FIELDS.items()})
        if set(case['calibration']) != set(observed):
            raise AssertionError('Calibration report field coverage differs from native oracle')
        for field, value in observed.items():
            if case['calibration'][field] != value:
                raise AssertionError(f'SPEC{case["spec_id"]} rider{case["rider_value"]} {field}: Rust {case["calibration"][field]} != native {value}')
            comparisons += 1
    return {'schema_version':1, 'passed':True, 'cases':len(cases), 'numeric_comparisons':comparisons,
            'exe_sha256':EXE_SHA, 'bikespec_sha256':SPEC_SHA, 'engine':'Unicorn 2.1.4',
            'code_range':['0x405ea0','0x406069'], 'spec_records':15, 'words_per_record':89,
            'input_rider_values':[50,75,145,200], 'binary_or_table_payload_exported':False,
            'scope':'bounded native spec-derived calibration only; not full handling/trajectory/condition regeneration parity'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('exe', type=Path)
    parser.add_argument('bikespec', type=Path)
    parser.add_argument('rust_report', type=Path)
    parser.add_argument('--receipt', type=Path)
    args = parser.parse_args()
    receipt = verify(args.exe.read_bytes(), args.bikespec.read_bytes(), json.loads(args.rust_report.read_text()))
    encoded = json.dumps(receipt, indent=2) + '\n'
    if args.receipt:
        args.receipt.parent.mkdir(parents=True, exist_ok=True)
        args.receipt.write_text(encoded)
    print(encoded, end='')


if __name__ == '__main__':
    main()
