//! Optional local SPEC metadata decoding. No retail data is embedded/exported.
//! Caller verifies the supported source hash before claiming retail calibration.
use rr_core::reference_calibration::{BikeSpec, SPEC_WORDS};
#[derive(Clone, Debug)]
pub struct NumberedSpec {
    pub id: u32,
    pub spec: BikeSpec,
}
fn take(bytes: &[u8], offset: usize, len: usize) -> Result<&[u8], String> {
    bytes
        .get(offset..offset.checked_add(len).ok_or("resource range overflow")?)
        .ok_or_else(|| "truncated SPEC metadata".into())
}
fn word(bytes: &[u8], offset: usize) -> Result<u32, String> {
    Ok(u32::from_le_bytes(
        take(bytes, offset, 4)?.try_into().unwrap(),
    ))
}
/// Supported local BIKESPEC format:15numbered SPEC payloads,89signed little-
/// endian words each. Unknown classes, duplicate IDs and overlapping ranges fail.
pub fn decode_specs(bytes: &[u8]) -> Result<Vec<NumberedSpec>, String> {
    if bytes.len() > 1_048_576 || take(bytes, 0, 4)? != b"CRSR" || take(bytes, 12, 4)? != b"LBTR" {
        return Err("unsupported SPEC resource header".into());
    }
    let table = word(bytes, 16)? as usize;
    if table < 20 || take(bytes, table, 4)? != b"LBTR" || word(bytes, table + 8)? != 15 {
        return Err("expected15SPEC records".into());
    }
    let records = table.checked_add(16).ok_or("resource table overflow")?;
    take(bytes, records, 15 * 32)?;
    let metadata_end = records + 15 * 32;
    let mut result = Vec::with_capacity(15);
    let mut ranges = Vec::new();
    for index in 0..15 {
        let row = records + index * 32;
        if take(bytes, row, 4)? != b"CEPS" {
            return Err("unsupported resource kind".into());
        }
        let id = word(bytes, row + 4)?;
        if !(1..=15).contains(&id) || result.iter().any(|s: &NumberedSpec| s.id == id) {
            return Err("duplicate or unsupported SPEC ID".into());
        }
        let start = word(bytes, row + 8)? as usize;
        let length = word(bytes, row + 12)? as usize;
        if length != SPEC_WORDS * 4 || start < metadata_end {
            return Err("invalid SPEC payload bounds".into());
        }
        let payload = take(bytes, start, length)?;
        let end = start + length;
        if ranges.iter().any(|&(a, b)| start < b && a < end) {
            return Err("overlapping SPEC payloads".into());
        }
        ranges.push((start, end));
        let mut words = [0; SPEC_WORDS];
        for (value, chunk) in words.iter_mut().zip(payload.chunks_exact(4)) {
            *value = i32::from_le_bytes(chunk.try_into().unwrap());
        }
        result.push(NumberedSpec {
            id,
            spec: BikeSpec::from_words(words),
        });
    }
    result.sort_unstable_by_key(|spec| spec.id);
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn independent_fixture() -> Vec<u8> {
        let mut bytes = vec![0; 576 + 15 * 356];
        bytes[..4].copy_from_slice(b"CRSR");
        bytes[12..16].copy_from_slice(b"LBTR");
        bytes[16..20].copy_from_slice(&64u32.to_le_bytes());
        bytes[64..68].copy_from_slice(b"LBTR");
        bytes[72..76].copy_from_slice(&15u32.to_le_bytes());
        for index in 0..15 {
            let row = 80 + index * 32;
            let payload = 576 + index * 356;
            bytes[row..row + 4].copy_from_slice(b"CEPS");
            for (offset, value) in [(4, index as u32 + 1), (8, payload as u32), (12, 356)] {
                bytes[row + offset..row + offset + 4].copy_from_slice(&value.to_le_bytes());
            }
            for word in 0..89 {
                let value = index as i32 * 1000 + word as i32;
                bytes[payload + word * 4..payload + word * 4 + 4]
                    .copy_from_slice(&value.to_le_bytes());
            }
        }
        bytes
    }
    #[test]
    fn independently_authored_numbered_specs_decode_without_proprietary_data() {
        let bytes = independent_fixture();
        let specs = decode_specs(&bytes).unwrap();
        assert_eq!(specs.len(), 15);
        assert_eq!(specs[0].id, 1);
        assert_eq!(specs[14].id, 15);
        assert_eq!(specs[0].spec.native_mass(), 6);
        assert_eq!(specs[14].spec.native_mass(), 14006);
        assert_eq!(specs[3].spec.copied_field(0x250), Some(3042));
        for cut in [0, 20, 79, 559, bytes.len() - 1] {
            assert!(decode_specs(&bytes[..cut]).is_err());
        }
        let mut invalid = bytes.clone();
        invalid[112 + 4..112 + 8].copy_from_slice(&1u32.to_le_bytes());
        assert!(decode_specs(&invalid).is_err());
        let mut invalid = bytes.clone();
        invalid[112 + 8..112 + 12].copy_from_slice(&576u32.to_le_bytes());
        assert!(decode_specs(&invalid).is_err());
        let mut invalid = bytes;
        invalid[80 + 12..80 + 16].copy_from_slice(&352u32.to_le_bytes());
        assert!(decode_specs(&invalid).is_err());
    }
}
