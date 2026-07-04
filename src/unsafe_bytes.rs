//! Small audited byte helpers used by fuzz targets and parsers.
//!
//! This module intentionally keeps `unsafe` isolated. The routines check bounds
//! before creating fixed-size arrays, and they do not dereference unaligned raw
//! pointers. They provide an ASan/MSan-visible boundary without intentionally
//! planting a memory bug.

pub fn read_u32_le(input:&[u8],offset:usize)->Option<u32>{let end=offset.checked_add(4)?;let bytes=input.get(offset..end)?;Some(u32::from_le_bytes([bytes[0],bytes[1],bytes[2],bytes[3]]))}
pub fn bounded_utf8_prefix(input:&[u8],max:usize)->&str{let n=input.len().min(max);core::str::from_utf8(&input[..n]).unwrap_or("")}
pub fn copy_to_fixed<const N:usize>(input:&[u8])->[u8;N]{let mut out=[0u8;N];let n=input.len().min(N);out[..n].copy_from_slice(&input[..n]);out}
