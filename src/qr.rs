//! Minimal zero-dependency ISO/IEC 18004 QR Code SVG generator (Byte mode, ECC L, Versions 1..=4).
//! Supports payloads up to 78 UTF-8 bytes (plenty for LAN URLs like `http://192.168.100.100:8080`).

struct VersionSpec {
    size: usize,
    data_cw: usize,
    ecc_cw: usize,
    align_pos: Option<usize>,
}

const VERSIONS: &[VersionSpec] = &[
    VersionSpec {
        size: 21,
        data_cw: 19,
        ecc_cw: 7,
        align_pos: None,
    },
    VersionSpec {
        size: 25,
        data_cw: 34,
        ecc_cw: 10,
        align_pos: Some(18),
    },
    VersionSpec {
        size: 29,
        data_cw: 55,
        ecc_cw: 15,
        align_pos: Some(22),
    },
    VersionSpec {
        size: 33,
        data_cw: 80,
        ecc_cw: 20,
        align_pos: Some(26),
    },
];

// ECC level L (01) + Mask 0 (000) -> BCH(15,5) XOR 101010000010010
const FORMAT_BITS_L_M0: u16 = 0x77C4;

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            p ^= a;
        }
        let carry = (a & 0x80) != 0;
        a <<= 1;
        if carry {
            a ^= 0x1D; // primitive poly x^8 + x^4 + x^3 + x^2 + 1 (0x11D)
        }
        b >>= 1;
    }
    p
}

fn rs_generator(degree: usize) -> Vec<u8> {
    let mut g = vec![1u8];
    let mut root = 1u8;
    for _ in 0..degree {
        let mut next = vec![0u8; g.len() + 1];
        for (j, &c) in g.iter().enumerate() {
            next[j] ^= c;
            next[j + 1] ^= gf_mul(c, root);
        }
        g = next;
        root = gf_mul(root, 2);
    }
    g
}

fn rs_remainder(data: &[u8], ecc_len: usize) -> Vec<u8> {
    let gen = rs_generator(ecc_len);
    let mut rem = vec![0u8; ecc_len];
    for &b in data {
        let factor = b ^ rem[0];
        rem.remove(0);
        rem.push(0);
        for (i, &coeff) in gen[1..].iter().enumerate() {
            rem[i] ^= gf_mul(coeff, factor);
        }
    }
    rem
}

fn encode_data_codewords(payload: &[u8], data_cw: usize) -> Vec<u8> {
    let mut bits: Vec<bool> = Vec::with_capacity(data_cw * 8);
    let push_bits = |bits: &mut Vec<bool>, val: u32, count: usize| {
        for i in (0..count).rev() {
            bits.push(((val >> i) & 1) != 0);
        }
    };

    // Byte mode indicator: 0100
    push_bits(&mut bits, 0b0100, 4);
    // Character count (8 bits for versions 1..=9)
    push_bits(&mut bits, payload.len() as u32, 8);
    for &b in payload {
        push_bits(&mut bits, b as u32, 8);
    }
    // Terminator (up to 4 zero bits)
    let remaining = (data_cw * 8).saturating_sub(bits.len());
    push_bits(&mut bits, 0, remaining.min(4));
    // Pad to byte boundary
    while !bits.len().is_multiple_of(8) {
        bits.push(false);
    }

    let mut cw = Vec::with_capacity(data_cw);
    for chunk in bits.chunks(8) {
        let mut byte = 0u8;
        for &bit in chunk {
            byte = (byte << 1) | u8::from(bit);
        }
        cw.push(byte);
    }
    let pads = [0xECu8, 0x11u8];
    let mut pi = 0;
    while cw.len() < data_cw {
        cw.push(pads[pi & 1]);
        pi += 1;
    }
    cw
}

fn place_finder(grid: &mut [Vec<bool>], used: &mut [Vec<bool>], top: usize, left: usize) {
    let n = grid.len() as isize;
    for dr in -1isize..=7 {
        for dc in -1isize..=7 {
            let r = top as isize + dr;
            let c = left as isize + dc;
            if r < 0 || c < 0 || r >= n || c >= n {
                continue;
            }
            let dark = if (0..=6).contains(&dr) && (0..=6).contains(&dc) {
                let edge = dr == 0 || dr == 6 || dc == 0 || dc == 6;
                let inner = (2..=4).contains(&dr) && (2..=4).contains(&dc);
                edge || inner
            } else {
                false
            };
            grid[r as usize][c as usize] = dark;
            used[r as usize][c as usize] = true;
        }
    }
}

fn place_alignment(grid: &mut [Vec<bool>], used: &mut [Vec<bool>], cr: usize, cc: usize) {
    for dr in -2isize..=2 {
        for dc in -2isize..=2 {
            let r = (cr as isize + dr) as usize;
            let c = (cc as isize + dc) as usize;
            let dist = dr.abs().max(dc.abs());
            grid[r][c] = dist == 2 || dist == 0;
            used[r][c] = true;
        }
    }
}

pub fn render_qr_svg(data: &str) -> Result<String, &'static str> {
    let bytes = data.as_bytes();
    if bytes.is_empty() {
        return Err("empty qr payload");
    }
    let spec = VERSIONS
        .iter()
        .find(|v| bytes.len() + 2 <= v.data_cw)
        .ok_or("qr payload too long")?;

    let mut codewords = encode_data_codewords(bytes, spec.data_cw);
    let ecc = rs_remainder(&codewords, spec.ecc_cw);
    codewords.extend_from_slice(&ecc);

    let n = spec.size;
    let mut grid = vec![vec![false; n]; n];
    let mut used = vec![vec![false; n]; n];

    place_finder(&mut grid, &mut used, 0, 0);
    place_finder(&mut grid, &mut used, 0, n - 7);
    place_finder(&mut grid, &mut used, n - 7, 0);

    if let Some(pos) = spec.align_pos {
        place_alignment(&mut grid, &mut used, pos, pos);
    }

    // Timing patterns
    for i in 8..(n - 8) {
        let dark = i % 2 == 0;
        grid[6][i] = dark;
        used[6][i] = true;
        grid[i][6] = dark;
        used[i][6] = true;
    }

    // Dark module & reserve format info strips
    grid[n - 8][8] = true;
    used[n - 8][8] = true;
    for i in 0..=8 {
        if !used[8][i] {
            used[8][i] = true;
        }
        if !used[i][8] {
            used[i][8] = true;
        }
    }
    for i in 0..8 {
        used[8][n - 1 - i] = true;
        if i < 7 {
            used[n - 1 - i][8] = true;
        }
    }

    // Place data bits in zig-zag order with Mask 0: (r + c) % 2 == 0
    let mut bit_idx = 0usize;
    let total_bits = codewords.len() * 8;
    let mut col = n as isize - 1;
    let mut upward = true;
    while col >= 0 {
        if col == 6 {
            col -= 1;
            continue;
        }
        for step in 0..n {
            let r = if upward { n - 1 - step } else { step };
            for offset in 0..2 {
                let c = (col - offset) as usize;
                if used[r][c] {
                    continue;
                }
                let mut bit = if bit_idx < total_bits {
                    let byte = codewords[bit_idx / 8];
                    ((byte >> (7 - (bit_idx % 8))) & 1) != 0
                } else {
                    false
                };
                bit_idx += 1;
                if (r + c) % 2 == 0 {
                    bit = !bit;
                }
                grid[r][c] = bit;
            }
        }
        col -= 2;
        upward = !upward;
    }

    // Write format info (MSB bit 14 -> LSB bit 0)
    let fmt_bit = |i: usize| ((FORMAT_BITS_L_M0 >> i) & 1) != 0;
    let tl_coords = [
        (8, 0),
        (8, 1),
        (8, 2),
        (8, 3),
        (8, 4),
        (8, 5),
        (8, 7),
        (8, 8),
        (7, 8),
        (5, 8),
        (4, 8),
        (3, 8),
        (2, 8),
        (1, 8),
        (0, 8),
    ];
    for (idx, &(r, c)) in tl_coords.iter().enumerate() {
        grid[r][c] = fmt_bit(14 - idx);
    }
    for i in 0..7 {
        grid[n - 1 - i][8] = fmt_bit(14 - i);
    }
    for i in 0..8 {
        grid[8][n - 8 + i] = fmt_bit(7 - i);
    }

    let qz = 4;
    let dim = n + qz * 2;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {dim} {dim}\" shape-rendering=\"crispEdges\"><rect width=\"{dim}\" height=\"{dim}\" fill=\"#fff\"/><path fill=\"#000\" d=\""
    );
    for (r, row) in grid.iter().enumerate() {
        for (c, &dark) in row.iter().enumerate() {
            if dark {
                svg.push_str(&format!("M{},{}h1v1h-1z", c + qz, r + qz));
            }
        }
    }
    svg.push_str("\"/></svg>");
    Ok(svg)
}
