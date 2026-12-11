//! Kripto murni modul bridging: HMAC-SHA256 heksadesimal untuk tanda tangan VClaim
//! (`PenandatanganBpjs` aplikasi lama). Implementasi SHA-256 mengikuti FIPS 180-4 karena
//! framework tidak menyingkap HMAC-SHA256 di API publiknya.

/// Tanda tangan HMAC-SHA256 atas satu pesan di bawah kunci, ditulis heksadesimal huruf kecil.
pub fn hmac_sha256_hex(kunci: &[u8], pesan: &[u8]) -> String {
    let mac = hmac_sha256(kunci, pesan);
    mac.iter().map(|b| format!("{b:02x}")).collect()
}

/// Ringkasan HMAC-SHA256: kunci dilapisi menjadi 64 bait, lalu hash dua lapis.
fn hmac_sha256(kunci: &[u8], pesan: &[u8]) -> [u8; 32] {
    let mut siap = kunci.to_vec();
    if siap.len() > 64 {
        siap = sha256(&siap).to_vec();
    }
    siap.resize(64, 0);

    let dalam: Vec<u8> = siap.iter().map(|b| b ^ 0x36).collect();
    let luar: Vec<u8> = siap.iter().map(|b| b ^ 0x5c).collect();

    let mut dalam_pesan = dalam;
    dalam_pesan.extend_from_slice(pesan);
    let ringkas_dalam = sha256(&dalam_pesan).to_vec();

    let mut luar_pesan = luar;
    luar_pesan.extend_from_slice(&ringkas_dalam);
    sha256(&luar_pesan)
}

/// Konstanta awal SHA-256 (8 kata pertama pecahan kuadrat prima).
const H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

/// Konstanta round SHA-256 (64 kata pertama pecahan kubik prima).
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
    0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
    0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
    0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
    0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
    0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

/// Ringkasan SHA-256 satu pesan.
fn sha256(pesan: &[u8]) -> [u8; 32] {
    let blok = padding(pesan);
    let mut h = H0;
    for potongan in blok.chunks(64) {
        proses_blok(&mut h, potongan);
    }

    let mut keluar = [0u8; 32];
    for (i, kata) in h.iter().enumerate() {
        keluar[i * 4..(i + 1) * 4].copy_from_slice(&kata.to_be_bytes());
    }
    keluar
}

/// Padding pesan: 0x80, nol sampai sisa 56, lalu panjang 64-bit besar-kecilan.
fn padding(pesan: &[u8]) -> Vec<u8> {
    let mut blok = pesan.to_vec();
    let panjang_bit = (pesan.len() as u64) * 8;
    blok.push(0x80);
    while blok.len() % 64 != 56 {
        blok.push(0);
    }
    blok.extend_from_slice(&panjang_bit.to_be_bytes());
    blok
}

/// Proses satu blok 64 byte ke dalam status h: jadwal pesan lalu 64 putaran kompresi.
fn proses_blok(h: &mut [u32; 8], potongan: &[u8]) {
    let mut w = [0u32; 64];
    for (i, kata) in potongan.chunks(4).enumerate() {
        w[i] = u32::from_be_bytes([kata[0], kata[1], kata[2], kata[3]]);
    }
    for i in 16..64 {
        let s0 = putar_kanan(w[i - 15], 7) ^ putar_kanan(w[i - 15], 18) ^ (w[i - 15] >> 3);
        let s1 = putar_kanan(w[i - 2], 17) ^ putar_kanan(w[i - 2], 19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
    }

    let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) = (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
    for i in 0..64 {
        let s1 = putar_kanan(e, 6) ^ putar_kanan(e, 11) ^ putar_kanan(e, 25);
        let pilih = (e & f) ^ (!e & g);
        let temp1 = hh
            .wrapping_add(s1)
            .wrapping_add(pilih)
            .wrapping_add(K[i])
            .wrapping_add(w[i]);
        let s0 = putar_kanan(a, 2) ^ putar_kanan(a, 13) ^ putar_kanan(a, 22);
        let mayor = (a ^ b) & c ^ (a & b);
        let temp2 = s0.wrapping_add(mayor);

        hh = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
    }

    h[0] = h[0].wrapping_add(a);
    h[1] = h[1].wrapping_add(b);
    h[2] = h[2].wrapping_add(c);
    h[3] = h[3].wrapping_add(d);
    h[4] = h[4].wrapping_add(e);
    h[5] = h[5].wrapping_add(f);
    h[6] = h[6].wrapping_add(g);
    h[7] = h[7].wrapping_add(hh);
}

/// Rotasi kanan 32-bit.
fn putar_kanan(nilai: u32, n: u32) -> u32 {
    nilai.rotate_right(n)
}
