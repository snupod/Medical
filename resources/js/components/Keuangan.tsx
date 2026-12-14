import type { ReactNode } from 'react';

/** Kelas sel kepala tabel standar halaman kasir/apotek. */
export const thCls =
    'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

/** Angka dari prop backend: Decimal model bisa tiba sebagai angka atau teks angka. */
export function angka(nilai: unknown): number {
    if (typeof nilai === 'number') return nilai;
    if (typeof nilai === 'string') {
        const bersih = nilai.replace(/\./g, '').replace(',', '.');
        const hasil = Number(bersih);
        return Number.isFinite(hasil) ? hasil : 0;
    }
    return 0;
}

/** Format rupiah Indonesia tanpa desimal ("Rp 50.000"); negatif dengan tanda minus. */
export function rupiah(nilai: unknown): string {
    const bulat = Math.round(angka(nilai));
    const teks = new Intl.NumberFormat('id-ID').format(bulat);
    return bulat < 0 ? `-Rp ${teks.replace('-', '')}` : `Rp ${teks}`;
}

/** Kartu ringkasan satu angka pada halaman kasir/apotek. */
export function KartuAngka({ judul, isi, sub }: { judul: string; isi: ReactNode; sub?: string }) {
    return (
        <div className="rounded-lg border border-stone-200 bg-white px-4 py-3 shadow-sm dark:border-stone-800 dark:bg-stone-900">
            <p className="text-xs font-medium tracking-wider text-stone-500 uppercase dark:text-stone-400">{judul}</p>
            <p className="mt-1 text-xl font-bold">{isi}</p>
            {sub ? <p className="mt-0.5 text-xs text-stone-500">{sub}</p> : null}
        </div>
    );
}

/** Lencana status kecil: hijau selesai/terkunci, merah batal/selisih, biru selebihnya. */
export function LencanaStatus({ status, label }: { status: string; label?: string }) {
    const hijau = ['selesai', 'terkunci', 'diverifikasi', 'dibayar', 'aktif', 'terbit'].includes(status);
    const merah = ['batal', 'dibatalkan', 'kadaluwarsa', 'selisih'].includes(status);
    const kelas = hijau
        ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
        : merah
          ? 'bg-red-50 text-red-700 dark:bg-red-950/40 dark:text-red-200'
          : 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200';
    return (
        <span className={`inline-flex rounded-full px-2 py-0.5 text-[11px] font-medium whitespace-nowrap ${kelas}`}>
            {label ?? status}
        </span>
    );
}

/** Panel seksi berjudul untuk halaman kasir/apotek. */
export function Panel({ judul, kanan, children }: { judul: string; kanan?: ReactNode; children: ReactNode }) {
    return (
        <section className="overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
            <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                <h2 className="text-sm font-semibold">{judul}</h2>
                {kanan}
            </div>
            {children}
        </section>
    );
}
