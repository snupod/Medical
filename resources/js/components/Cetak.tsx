import { useEffect, type ReactNode } from 'react';

import { btnPrimary } from './Controls';
import { rupiah } from './Keuangan';

export { rupiah };

interface Props {
    /** Ukuran `@page`, mis. `A4 portrait`, `A5 landscape`, `80mm 100mm`. */
    ukuran: string;
    judul: string;
    children: ReactNode;
}

/**
 * Kerangka halaman cetak: toolbar layar (tersembunyi saat dicetak), ukuran kertas
 * `@page`, dan cetak otomatis sekali saat halaman dibuka. Isi dokumen adalah anaknya.
 */
export function DokumenCetak({ ukuran, judul, children }: Props) {
    useEffect(() => {
        const t = setTimeout(() => window.print(), 400);
        return () => clearTimeout(t);
    }, []);

    return (
        <div className="min-h-screen bg-stone-100 text-black print:bg-white">
            <style>{`@page { size: ${ukuran}; margin: 10mm; }`}</style>
            <div className="mx-auto w-full max-w-5xl px-4 py-4 print:p-0">
                <div className="mb-4 flex items-center justify-between gap-2 print:hidden">
                    <h1 className="text-lg font-bold text-stone-800 dark:text-stone-100">{judul}</h1>
                    <button type="button" className={btnPrimary} onClick={() => window.print()}>
                        <i className="fa-solid fa-print" aria-hidden="true" />
                        Cetak
                    </button>
                </div>
                <div className="bg-white p-5 shadow-sm print:p-0 print:shadow-none">{children}</div>
            </div>
        </div>
    );
}

/** Kepala dokumen: nama klinik, alamat, dan telepon dari pengaturan bersama. */
export function KepalaDokumen({
    nama,
    alamat,
    telepon,
    judul,
}: {
    nama?: string | null;
    alamat?: string | null;
    telepon?: string | null;
    judul: string;
}) {
    return (
        <div>
            <p className="text-base font-bold">{nama || 'Klinik'}</p>
            {alamat ? <p className="text-xs whitespace-pre-line">{alamat}</p> : null}
            {telepon ? <p className="text-xs">{telepon}</p> : null}
            <hr className="my-2 border-black" />
            <p className="my-2 text-center text-sm font-bold">{judul}</p>
        </div>
    );
}

/** Baris label-nilai dokumen cetak. */
export function BarisInfo({ label, nilai }: { label: string; nilai: ReactNode }) {
    return (
        <p className="text-xs">
            <span className="inline-block w-36 font-medium">{label}</span>
            <span className="mr-2">:</span>
            {nilai ?? '-'}
        </p>
    );
}

export const thCetak = 'border border-black px-2 py-1 text-left text-xs font-bold';
export const tdCetak = 'border border-black px-2 py-1 text-xs';
