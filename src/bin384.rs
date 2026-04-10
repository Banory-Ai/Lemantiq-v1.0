// src/bin384.rs
//! Recherche binaire ultra-rapide pour 500 k docs / 2 M vecteurs i8-384
//! Aucune crate externe ; SIMD limité au popcnt (disponible sur tout x86_64 depuis 2008).


use rayon::prelude::*;

//------------------------------------------------------------------
// 1. Types
//------------------------------------------------------------------
/// 384 bits → 6×u64 (little-endian)
pub type Bin384 = [u64; 6];

/// Vecteur i8 centré (on binarise au seuil 0)
pub type Vec384 = [i8; 384];

//------------------------------------------------------------------
// 2. Binarisation
//------------------------------------------------------------------
pub fn binarize(v: &Vec384) -> Bin384 {
    let mut b = [0u64; 6];
    for (idx, &byte) in v.iter().enumerate() {
        if byte > 0 {
            b[idx / 64] |= 1 << (idx % 64);
        }
    }
    b
}

//------------------------------------------------------------------
// 3. Distance Hamming (popcnt)
//------------------------------------------------------------------
#[inline(always)]
pub fn hamming(a: &Bin384, b: &Bin384) -> u32 {
    a.iter().zip(b.iter()).map(|(&a, &b)| (a ^ b).count_ones()).sum()
}

//------------------------------------------------------------------
// 4. Tri partiel (Top K)
//------------------------------------------------------------------
pub fn top_k(mut v: Vec<(u32, u32)>, k: usize) -> Vec<(u32, u32)> {
    if v.len() <= k {
        v.sort_by_key(|&(_, d)| d);
        return v;
    }
    // Correction de l'avertissement: on utilise _pivot
    let _pivot = v.select_nth_unstable_by_key(k, |&(_, d)| d);
    v.truncate(k);
    v.sort_by_key(|&(_, d)| d);
    v
}

//------------------------------------------------------------------
// 5. Recherche parallèle
//------------------------------------------------------------------
pub fn search_binary(query: &Vec384, base: &[Bin384], k: usize) -> Vec<(u32, u32)> {
    let q = binarize(query);
    let scratch: Vec<_> = base
        .par_iter()
        .enumerate()
        .map(|(i, b)| (i as u32, hamming(&q, b)))
        .collect();
    top_k(scratch, k)
}

//------------------------------------------------------------------
// 6. Raffinement cosinus i8 exact (optionnel)
//------------------------------------------------------------------
pub fn cosine_i8(a: &Vec384, b: &Vec384) -> f32 {
    let mut num: i32 = 0;
    let mut den_a: i32 = 0;
    let mut den_b: i32 = 0;
    for i in 0..384 {
        let ai = a[i] as i32;
        let bi = b[i] as i32;
        num += ai * bi;
        den_a += ai * ai;
        den_b += bi * bi;
    }
    num as f32 / ((den_a as f32).sqrt() * (den_b as f32).sqrt())
}