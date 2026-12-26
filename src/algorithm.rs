//! libpHash Marr–Hildreth fingerprint with alpha 2 and level 1.
//! The 64 neighborhoods each contribute nine bits, in raster order.

use crate::Rgb;
use perceptual_core::pixels::pack_hex;
use std::array;

const SIZE: usize = 512;
const RADIUS: usize = 8;
const DIAMETER: usize = 2 * RADIUS + 1;

/// CImg's default blur at sigma 1 uses the recursive Deriche filter.
/// Retain the byte conversion after each axis and replicate boundary pixels.
///
/// # Panics
/// When processing two or more samples, the input must contain the
/// element at index `(forward.len() - 1) * step`.
pub fn blur_line(line: &mut [u8], step: usize, forward: &mut [f32]) {
    if forward.len() < 2 {
        return;
    }
    let alpha = 1.695_f32;
    let e = (-alpha).exp();
    let b1 = -2.0 * e;
    let b2 = (-2.0 * alpha).exp();
    let a0 = (1.0 - e) * (1.0 - e) / (1.0 + 2.0 * alpha * e - b2);
    let a1 = a0 * (alpha - 1.0) * e;
    let a2 = a0 * (alpha + 1.0) * e;
    let a3 = -a0 * b2;

    let mut prev = line[0] as f32;
    let mut y1 = (a0 + a1) / (1.0 + b1 + b2) * prev;
    let mut y2 = y1;
    for (i, out) in forward.iter_mut().enumerate() {
        let x = line[i * step] as f32;
        *out = a0 * x + a1 * prev - b1 * y1 - b2 * y2;
        (prev, y1, y2) = (x, *out, y1);
    }
    let mut next = prev;
    let mut next2 = next;
    y1 = (a2 + a3) / (1.0 + b1 + b2) * next;
    y2 = y1;
    for (i, &out) in forward.iter().enumerate().rev() {
        let y = a2 * next + a3 * next2 - b1 * y1 - b2 * y2;
        let x = &mut line[i * step];
        (next, next2, y1, y2) = (*x as f32, next, y, y1);
        *x = (out + y) as u8;
    }
}

// CImg resize mode 5 averages over an interval when shrinking and interpolates
// with a cubic when enlarging. Transpose each pass so both axes use rows.
fn resize_transposed(data: &[u8], width: usize) -> Vec<u8> {
    let height = data.len() / width;
    let mut result = vec![0; SIZE * height];
    let mut pos = 0.0_f64;
    let step = (width - 1) as f64 / (SIZE - 1) as f64;
    for (i, column) in result.chunks_exact_mut(height).enumerate() {
        if width >= SIZE {
            let start = i * width;
            let end = start + width;
            for (out, row) in column.iter_mut().zip(data.chunks_exact(width)) {
                let mut total = 0;
                let mut left = start;
                while left < end {
                    let x = left / SIZE;
                    let right = end.min((x + 1) * SIZE);
                    total += (right - left) * row[x] as usize;
                    left = right;
                }
                *out = (total / width) as u8;
            }
        } else {
            let x = pos as usize;
            let t = pos.fract();
            let indices = [
                x.saturating_sub(1),
                x,
                (x + 1).min(width - 1),
                (x + 2).min(width - 1),
            ];
            for (out, row) in column.iter_mut().zip(data.chunks_exact(width)) {
                let [a, b, c, d] = indices.map(|j| row[j] as f64);
                *out = (b + 0.5
                    * (t * (c - a)
                        + t * t * (2.0 * a - 5.0 * b + 4.0 * c - d)
                        + t * t * t * (-a + 3.0 * b - 3.0 * c + d))) as u8;
            }
            pos = (pos + step).min((width - 1) as f64);
        }
    }
    result
}

fn prepare(image: &Rgb<'_>) -> Vec<u8> {
    let (w, h) = (image.width, image.height);
    let mut gray: Vec<u8> = image
        .pixels
        .chunks_exact(3)
        .map(|p| {
            let [r, g, b] = [p[0], p[1], p[2]].map(u32::from);
            (16 + ((66 * r + 129 * g + 25 * b + 128) >> 8)) as u8
        })
        .collect();
    let mut scratch = vec![0.0; w.max(h)];
    for row in gray.chunks_exact_mut(w) {
        blur_line(row, 1, &mut scratch[..w]);
    }
    for x in 0..w {
        blur_line(&mut gray[x..], w, &mut scratch[..h]);
    }
    let mut data = resize_transposed(&resize_transposed(&gray, w), h);
    let lo = *data.iter().min().unwrap() as usize;
    let span = *data.iter().max().unwrap() as usize - lo;
    if span > 0 {
        // CImg counts with 256 bins, then looks up the CDF on a 0..255 scale.
        let mut cdf = [0_usize; 256];
        for &v in &data {
            cdf[((v as usize - lo) * 256 / span).min(255)] += 1;
        }
        for i in 1..256 {
            cdf[i] += cdf[i - 1];
        }
        for v in &mut data {
            let idx = (*v as usize - lo) * 255 / span;
            *v = (lo + span * cdf[idx] / (SIZE * SIZE)) as u8;
        }
    }
    data
}

fn correlate(data: &[u8]) -> Vec<f32> {
    let kernel: [[f32; DIAMETER]; DIAMETER] = array::from_fn(|j| {
        array::from_fn(|i| {
            let x = i.abs_diff(RADIUS);
            let y = j.abs_diff(RADIUS);
            // GetMHKernel evaluates both exp and the product as float.
            // Rounding only the final weight can flip nearly tied blocks.
            let r2 = (x * x + y * y) as f32 * 0.25;
            (2.0 - r2) * (-0.5 * r2).exp()
        })
    });
    const PITCH: usize = SIZE + 2 * RADIUS;
    let mut padded = vec![0.0; SIZE * PITCH];
    for (src, row) in data.chunks_exact(SIZE).zip(padded.chunks_exact_mut(PITCH)) {
        for (x, v) in row.iter_mut().enumerate() {
            *v = src[x.saturating_sub(RADIUS).min(SIZE - 1)] as f32;
        }
    }
    // Accumulate a row at once so the compiler can vectorize across pixels
    // without changing the order of the single-precision sums.
    let mut response = vec![0.0; SIZE * SIZE];
    for (y, out) in response.chunks_exact_mut(SIZE).enumerate() {
        for (j, weights) in kernel.iter().enumerate() {
            let base = (y + j).saturating_sub(RADIUS).min(SIZE - 1) * PITCH;
            for (i, &weight) in weights.iter().enumerate() {
                let samples = &padded[base + i..base + i + SIZE];
                for (dst, &v) in out.iter_mut().zip(samples) {
                    *dst += v * weight;
                }
            }
        }
    }
    response
}

pub fn hash(image: &Rgb<'_>) -> Vec<String> {
    let response = correlate(&prepare(image));
    let min = response.iter().copied().fold(f32::INFINITY, f32::min);
    let max = response.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if min == max {
        return vec!["0".repeat(144)];
    }
    // The fourth block on either axis is skipped between neighborhoods.
    let bits = (0..64).flat_map(|region| {
        let sums: [f32; 9] = array::from_fn(|index| {
            let x = (region % 8 * 4 + index % 3) * 16;
            let y = (region / 8 * 4 + index / 3) * 16;
            let mut sum = 0.0_f64;
            for row in y..y + 16 {
                let base = row * SIZE + x;
                for v in &response[base..base + 16] {
                    sum += f64::from((v - min) / (max - min));
                }
            }
            sum as f32
        });
        let mean = (sums.map(f64::from).iter().sum::<f64>() / 9.0) as f32;
        sums.map(|v| v > mean)
    });
    vec![pack_hex(bits)]
}

#[test]
fn keeps_libphash_decisions_for_nearly_equal_block_sums() {
    // ph_mh_imagehash (pHash e5bdad184), RGB checkerboard starting with black.
    let pixels = (0..SIZE * SIZE)
        .flat_map(|i| {
            let parity = (i / SIZE + i % SIZE) % 2;
            [255 * parity as u8; 3]
        })
        .collect::<Vec<_>>();
    let image = Rgb {
        width: SIZE,
        height: SIZE,
        pixels: &pixels,
    };
    assert_eq!(
        hash(&image),
        [concat!(
            "8000000000000000006d80000000000000006d8000000000",
            "0000006d80000000000000006d80000000000000006d8000",
            "0000000000006d80000000000000006d8000000000000000"
        )]
    );
}

#[test]
fn matches_libphash_on_rgb_pngs() {
    // Reference vectors from engine.image_print("lib-mh", image).
    assert_eq!(
        hash(&Rgb {
            width: 1,
            height: 1,
            pixels: &[0; 3]
        }),
        ["0".repeat(144)]
    );
    for (width, height, expected) in [
        (
            10,
            8,
            concat!(
                "f3568c7163e24e384fa8d95ad82a3957d0e05dfa039871ef",
                "21f30f0fe05553cb4363936c4924c8f07a691c0f6eda3c18",
                "1c13c4e391ccfc0f9d72d95d77484e2da738a25439d43ea6"
            ),
        ),
        (
            519,
            628,
            concat!(
                "c952cca9285db5a5c996a4a93a5495265a92b4c95a569d2a",
                "4a93b4c95a548d2b4e95a5695ab4ad2b4695a54ad2b6e99b",
                "56d5a34ad2b6694b72c9ab6ed1b5695b36ada96695b52c5a"
            ),
        ),
    ] {
        let mut pixels = Vec::with_capacity(width * height * 3);
        for y in 0..height {
            for x in 0..width {
                pixels.extend([
                    (x * 37 + y * 17 + x * y) as u8,
                    (y * 51 + x * 5) as u8,
                    (x * 11 + y * 23) as u8,
                ]);
            }
        }
        assert_eq!(
            hash(&Rgb {
                width,
                height,
                pixels: &pixels
            }),
            [expected]
        );
    }
}
