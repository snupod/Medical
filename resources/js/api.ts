// Pemanggilan JSON dari halaman: token CSRF dari cookie dan galat yang seragam.

/** Galat balasan server: pesan umum dan galat per bidang (bila ada). */
export class GalatApi extends Error {
    bidang: Record<string, string[]>;

    constructor(pesan: string, bidang: Record<string, string[]> = {}) {
        super(pesan);
        this.name = 'GalatApi';
        this.bidang = bidang;
    }
}

function tokenCsrf(): string | null {
    const cocok = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
    return cocok ? decodeURIComponent(cocok[1]) : null;
}

/** Ambil JSON GET; status bukan 2xx menjadi `GalatApi`. */
export async function ambilJson<T>(url: string): Promise<T> {
    const respons = await fetch(url, {
        credentials: 'same-origin',
        headers: { Accept: 'application/json' },
    });
    const isi = (await respons.json().catch(() => ({}))) as { message?: string };
    if (!respons.ok) {
        throw new GalatApi(isi.message ?? `Permintaan gagal (${respons.status}).`);
    }

    return isi as T;
}

/** Satu pengumuman perubahan pada aliran papan pendaftaran (`GET /api/pendaftaran/aliran`). */
export interface PerubahanPapan {
    jenis: string;
    tanggal?: string;
}

/**
 * Langganan aliran perubahan papan untuk satu tanggal lewat server-sent events.
 * Koneksi hanya menerima pengumuman saat papan berubah; peramban menyambung ulang sendiri
 * bila putus dan server mengirim `sambung` saat tersambung sehingga papan bisa disegarkan.
 * Kembalikan pemanggil tutup untuk menutup koneksi.
 */
export function aliranPapan(
    tanggal: string,
    onPesan: (perubahan: PerubahanPapan) => void,
    onStatus?: (hidup: boolean) => void,
    token?: string,
): () => void {
    const dasar = token ? '/monitor/aliran' : '/api/pendaftaran/aliran';
    const tokenQuery = token ? `&token=${encodeURIComponent(token)}` : '';
    const sumber = new EventSource(`${dasar}?tanggal=${encodeURIComponent(tanggal)}${tokenQuery}`, {
        withCredentials: true,
    });
    sumber.onopen = () => onStatus?.(true);
    sumber.onerror = () => onStatus?.(false);
    sumber.addEventListener('papan', (event) => {
        try {
            onPesan(JSON.parse((event as MessageEvent<string>).data) as PerubahanPapan);
        } catch {
            // Pengumuman tak terbaca diabaikan; papan tetap segar dari pengumuman berikutnya.
        }
    });

    return () => sumber.close();
}

/** Satu pengumuman perubahan pada aliran permintaan gudang (`GET /api/gudang/aliran`). */
export interface PerubahanPermintaan {
    jenis: string;
    kode_request?: string;
}

/**
 * Langganan aliran perubahan permintaan barang lewat server-sent events.
 * Kembalikan pemanggil tutup untuk menutup koneksi.
 */
export function aliranPermintaan(
    onPesan: (perubahan: PerubahanPermintaan) => void,
    onStatus?: (hidup: boolean) => void,
): () => void {
    const sumber = new EventSource('/api/gudang/aliran', { withCredentials: true });
    sumber.onopen = () => onStatus?.(true);
    sumber.onerror = () => onStatus?.(false);
    sumber.addEventListener('permintaan', (event) => {
        try {
            onPesan(JSON.parse((event as MessageEvent<string>).data) as PerubahanPermintaan);
        } catch {
            // Pengumuman tak terbaca diabaikan; halaman tetap segar dari pengumuman berikutnya.
        }
    });

    return () => sumber.close();
}

/** Kirim JSON POST; status bukan 2xx atau `success: false` menjadi `GalatApi`. */
export async function kirimJson<T>(url: string, badan: unknown): Promise<T> {
    return kirimJsonMetode<T>('POST', url, badan);
}

/** Kirim JSON dengan metode bebas (POST/PUT/DELETE); respons bukan 2xx menjadi `GalatApi`. */
export async function kirimJsonMetode<T>(metode: string, url: string, badan?: unknown): Promise<T> {
    const respons = await fetch(url, {
        method: metode,
        credentials: 'same-origin',
        headers: {
            Accept: 'application/json',
            'Content-Type': 'application/json',
            'X-XSRF-TOKEN': tokenCsrf() ?? '',
        },
        body: badan === undefined ? undefined : JSON.stringify(badan),
    });
    const isi = (await respons.json().catch(() => ({}))) as {
        message?: string;
        errors?: Record<string, string[]>;
        success?: boolean;
    };
    if (!respons.ok || isi.success === false) {
        throw new GalatApi(isi.message ?? `Permintaan gagal (${respons.status}).`, isi.errors ?? {});
    }

    return isi as T;
}
