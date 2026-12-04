//! Safe bounds-checked LZO1X-1 decompressor for `OPRW` terrain elevation streams.

/// Decompresses an LZO1X-1 stream from `input` into `output`, returning
/// `(decompressed_len, compressed_bytes_consumed)`.
pub fn lzo1x_decompress_safe(
    input: &[u8],
    output: &mut [u8],
) -> Result<(usize, usize), &'static str> {
    if input.is_empty() {
        return Err("empty LZO1X input");
    }
    let mut ip = 0_usize;
    let mut op = 0_usize;
    let mut t: usize = 0;

    let read_u8 = |idx: &mut usize| -> Result<usize, &'static str> {
        let b = *input.get(*idx).ok_or("LZO1X input EOF")?;
        *idx += 1;
        Ok(b as usize)
    };

    let copy_literals = |ip: &mut usize,
                         op: &mut usize,
                         count: usize,
                         out: &mut [u8]|
     -> Result<(), &'static str> {
        let src = input
            .get(*ip..*ip + count)
            .ok_or("literal input overflow")?;
        let dst = out
            .get_mut(*op..*op + count)
            .ok_or("literal output overflow")?;
        dst.copy_from_slice(src);
        *ip += count;
        *op += count;
        Ok(())
    };

    let copy_match =
        |m_pos: usize, op: &mut usize, count: usize, out: &mut [u8]| -> Result<(), &'static str> {
            if m_pos >= *op || *op + count > out.len() {
                return Err("invalid LZO1X match window");
            }
            for k in 0..count {
                out[*op + k] = out[m_pos + k];
            }
            *op += count;
            Ok(())
        };

    let mut enter_match_directly = false;
    let mut enter_match_next = false;

    if input[0] > 17 {
        t = read_u8(&mut ip)? - 17;
        if t < 4 {
            enter_match_next = true;
        } else {
            copy_literals(&mut ip, &mut op, t, output)?;
            t = read_u8(&mut ip)?;
            if t >= 16 {
                enter_match_directly = true;
            } else {
                let next_b = read_u8(&mut ip)?;
                let back = 1 + 0x0800 + (t >> 2) + (next_b << 2);
                let m_pos = op.checked_sub(back).ok_or("match before start")?;
                copy_match(m_pos, &mut op, 3, output)?;
                t = input[ip - 2] as usize & 3;
                if t != 0 {
                    enter_match_next = true;
                }
            }
        }
    }

    loop {
        if !enter_match_directly && !enter_match_next {
            t = read_u8(&mut ip)?;
            if t < 16 {
                if t == 0 {
                    while *input.get(ip).ok_or("zero run EOF")? == 0 {
                        t += 255;
                        ip += 1;
                    }
                    t += 15 + read_u8(&mut ip)?;
                }
                copy_literals(&mut ip, &mut op, t + 3, output)?;
                t = read_u8(&mut ip)?;
                if t < 16 {
                    let next_b = read_u8(&mut ip)?;
                    let back = 1 + 0x0800 + (t >> 2) + (next_b << 2);
                    let m_pos = op.checked_sub(back).ok_or("first-run match underflow")?;
                    copy_match(m_pos, &mut op, 3, output)?;
                    t = input[ip - 2] as usize & 3;
                    if t == 0 {
                        continue;
                    }
                    enter_match_next = true;
                }
            }
        }

        enter_match_directly = false;

        loop {
            if enter_match_next {
                enter_match_next = false;
                copy_literals(&mut ip, &mut op, t, output)?;
                t = read_u8(&mut ip)?;
            }

            if t >= 64 {
                let next_b = read_u8(&mut ip)?;
                let back = 1 + ((t >> 2) & 7) + (next_b << 3);
                let len = (t >> 5) + 1;
                let m_pos = op.checked_sub(back).ok_or("m64 underflow")?;
                copy_match(m_pos, &mut op, len, output)?;
            } else if t >= 32 {
                t &= 31;
                if t == 0 {
                    while *input.get(ip).ok_or("m32 zero run EOF")? == 0 {
                        t += 255;
                        ip += 1;
                    }
                    t += 31 + read_u8(&mut ip)?;
                }
                let b0 = read_u8(&mut ip)?;
                let b1 = read_u8(&mut ip)?;
                let back = 1 + (b0 >> 2) + (b1 << 6);
                let m_pos = op.checked_sub(back).ok_or("m32 underflow")?;
                copy_match(m_pos, &mut op, t + 2, output)?;
            } else if t >= 16 {
                let mut back = (t & 8) << 11;
                t &= 7;
                if t == 0 {
                    while *input.get(ip).ok_or("m16 zero run EOF")? == 0 {
                        t += 255;
                        ip += 1;
                    }
                    t += 7 + read_u8(&mut ip)?;
                }
                let b0 = read_u8(&mut ip)?;
                let b1 = read_u8(&mut ip)?;
                back += (b0 >> 2) + (b1 << 6);
                if back == 0 {
                    return Ok((op, ip));
                }
                back += 0x4000;
                let m_pos = op.checked_sub(back).ok_or("m16 underflow")?;
                copy_match(m_pos, &mut op, t + 2, output)?;
            } else {
                let next_b = read_u8(&mut ip)?;
                let back = 1 + (t >> 2) + (next_b << 2);
                let m_pos = op.checked_sub(back).ok_or("m0 underflow")?;
                copy_match(m_pos, &mut op, 2, output)?;
            }

            t = input[ip - 2] as usize & 3;
            if t == 0 {
                break;
            }
            enter_match_next = true;
        }
    }
}
