import { usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode, type RefObject } from 'react';

import { kamus } from '../bahasa';
import type { SharedProps } from '../types';

export const inputCls =
    'w-full rounded-md border border-stone-300 bg-white px-3 py-2 text-sm text-stone-900 shadow-sm outline-none focus:border-brand focus:ring-2 focus:ring-brand/30 disabled:bg-stone-100 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-100 dark:disabled:bg-stone-900';

export const btnPrimary =
    'inline-flex items-center justify-center gap-2 rounded-md bg-brand px-4 py-2 text-sm font-medium text-white shadow-sm hover:bg-brand-dark disabled:cursor-not-allowed disabled:opacity-50';

export const btnSecondary =
    'inline-flex items-center justify-center gap-2 rounded-md border border-stone-300 bg-white px-4 py-2 text-sm font-medium text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700';

export const btnDanger =
    'inline-flex items-center justify-center gap-2 rounded-md bg-red-700 px-4 py-2 text-sm font-medium text-white shadow-sm hover:bg-red-800 disabled:cursor-not-allowed disabled:opacity-50';

export function Field({
    label,
    error,
    hint,
    children,
}: {
    label: string;
    error?: string;
    hint?: string;
    children: ReactNode;
}) {
    return (
        <label className="block">
            <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">{label}</span>
            {children}
            {hint && !error ? <span className="mt-1 block text-xs text-stone-500">{hint}</span> : null}
            {error ? <span className="mt-1 block text-xs font-medium text-red-700">{error}</span> : null}
        </label>
    );
}

/**
 * Toast kanan atas: ikon menurut jenis, pesan, tombol X, bar progres 5 detik.
 * Saat keluar, toast bergeser ke kanan sambil memudar (dipakai Flash dan galat login).
 */
export function ToastAlert({
    pesan,
    jenis,
    kunci,
    keluar,
    labelTutup,
    onTutup,
}: {
    pesan: string;
    jenis: 'sukses' | 'galat';
    kunci: number;
    keluar: boolean;
    labelTutup: string;
    onTutup: () => void;
}) {
    const galat = jenis === 'galat';
    return (
        <div
            role="alert"
            className={`fixed top-4 right-4 z-50 w-80 max-w-[calc(100vw-2rem)] overflow-hidden rounded-lg border bg-white shadow-xl ${
                galat ? 'border-red-200' : 'border-emerald-200'
            } transition-all duration-300 ease-in ${keluar ? 'translate-x-[120%] opacity-0' : 'translate-x-0 opacity-100'}`}
        >
            <div className="flex items-start gap-3 p-4">
                {galat ? (
                    <i
                        className="fa-solid fa-triangle-exclamation mt-0.5 shrink-0 text-red-600 text-xl"
                        aria-hidden="true"
                    />
                ) : (
                    <i
                        className="fa-solid fa-circle-check mt-0.5 shrink-0 text-emerald-600 text-xl"
                        aria-hidden="true"
                    />
                )}
                <p className="flex-1 text-sm text-stone-800 dark:text-stone-100">{pesan}</p>
                <button
                    type="button"
                    onClick={onTutup}
                    aria-label={labelTutup}
                    className="shrink-0 cursor-pointer text-stone-400 hover:text-stone-700 dark:hover:text-stone-200"
                >
                    <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                </button>
            </div>
            <div className={`h-1 ${galat ? 'bg-red-100' : 'bg-emerald-100'}`}>
                <div key={kunci} className={`toast-bar h-full ${galat ? 'bg-red-500' : 'bg-emerald-500'}`} />
            </div>
        </div>
    );
}

/** Toast lokal halaman (balasan fetch JSON): auto-hilang 5 detik, `kunci` baru memulai ulang. */
export function ToastLokal({
    pesan,
    jenis,
    kunci,
    labelTutup,
    onTutup,
}: {
    pesan: string;
    jenis: 'sukses' | 'galat';
    kunci: number;
    labelTutup: string;
    onTutup: () => void;
}) {
    const [keluar, setKeluar] = useState(false);
    const tutupRef = useRef(onTutup);
    tutupRef.current = onTutup;

    useEffect(() => {
        setKeluar(false);
        const t1 = window.setTimeout(() => setKeluar(true), 5000);
        const t2 = window.setTimeout(() => tutupRef.current(), 5300);
        return () => {
            window.clearTimeout(t1);
            window.clearTimeout(t2);
        };
    }, [kunci]);

    return (
        <ToastAlert
            pesan={pesan}
            jenis={jenis}
            kunci={kunci}
            keluar={keluar}
            labelTutup={labelTutup}
            onTutup={() => {
                setKeluar(true);
                window.setTimeout(() => tutupRef.current(), 300);
            }}
        />
    );
}

function ToastFlash({ pesan, jenis, labelTutup }: { pesan: string; jenis: 'sukses' | 'galat'; labelTutup: string }) {
    const [keluar, setKeluar] = useState(false);
    const [tampil, setTampil] = useState(true);

    useEffect(() => {
        if (!tampil) return;
        const t1 = window.setTimeout(() => setKeluar(true), 5000);
        const t2 = window.setTimeout(() => setTampil(false), 5300);
        return () => {
            window.clearTimeout(t1);
            window.clearTimeout(t2);
        };
    }, [tampil]);

    if (!tampil) return null;
    return (
        <ToastAlert
            pesan={pesan}
            jenis={jenis}
            kunci={0}
            keluar={keluar}
            labelTutup={labelTutup}
            onTutup={() => {
                setKeluar(true);
                window.setTimeout(() => setTampil(false), 300);
            }}
        />
    );
}

/** Modal konfirmasi hapus: ikon tong sampah, judul, keterangan, Batal/Hapus. */
export function ModalHapus({
    judul,
    keterangan,
    labelBatal,
    labelHapus,
    terbuka,
    onBatal,
    onYa,
}: {
    judul: string;
    keterangan: string;
    labelBatal: string;
    labelHapus: string;
    terbuka: boolean;
    onBatal: () => void;
    onYa: () => void;
}) {
    if (!terbuka) return null;
    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4"
            onMouseDown={(e) => {
                if (e.target === e.currentTarget) onBatal();
            }}
        >
            <div
                role="alertdialog"
                aria-modal="true"
                aria-label={judul}
                className="flex w-full max-w-sm flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
            >
                <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                    <h3 className="font-semibold">{judul}</h3>
                    <button
                        type="button"
                        onClick={onBatal}
                        aria-label={labelBatal}
                        className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                    >
                        <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                    </button>
                </div>
                <div className="px-5 py-4 text-center">
                    <span className="mx-auto flex size-12 items-center justify-center rounded-full bg-red-50 text-red-600 dark:bg-red-950/40 dark:text-red-300">
                        <i className="fa-solid fa-trash text-xl" aria-hidden="true" />
                    </span>
                    <p className="text-sm text-stone-500">{keterangan}</p>
                </div>
                <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                    <button type="button" className={btnSecondary} onClick={onBatal}>
                        {labelBatal}
                    </button>
                    <button type="button" className={btnDanger} onClick={onYa}>
                        {labelHapus}
                    </button>
                </div>
            </div>
        </div>
    );
}

/**
 * Pintasan keyboard halaman master: `/` fokus filter, `N` tambah data, `Esc` tutup modal.
 * Tidak aktif saat mengetik di input/textarea/select (selain Esc).
 */
export function usePintasanMaster(opts: {
    onTambah: () => void;
    onEscape: () => void;
    refCari?: RefObject<HTMLInputElement | null>;
}) {
    const refOpts = useRef(opts);
    refOpts.current = opts;

    useEffect(() => {
        const handler = (e: KeyboardEvent) => {
            if (e.key === 'Escape') {
                refOpts.current.onEscape();
                return;
            }
            if (e.metaKey || e.ctrlKey || e.altKey) return;
            const target = e.target as HTMLElement | null;
            if (target?.closest('input, textarea, select, [contenteditable]')) return;
            if (e.key === '/') {
                e.preventDefault();
                refOpts.current.refCari?.current?.focus();
            } else if (e.key.toLowerCase() === 'n') {
                e.preventDefault();
                refOpts.current.onTambah();
            }
        };
        window.addEventListener('keydown', handler);
        return () => window.removeEventListener('keydown', handler);
    }, []);
}

/** Nomor halaman paginasi: jendela di sekitar halaman aktif dengan elipsis di kedua ujung jauh. */
export function NomorHalaman({
    aktif,
    total,
    onPilih,
}: {
    aktif: number;
    total: number;
    onPilih: (halaman: number) => void;
}) {
    const daftar: (number | '...')[] = [];
    if (total <= 7) {
        for (let n = 1; n <= total; n++) daftar.push(n);
    } else {
        const tengah = [aktif - 1, aktif, aktif + 1].filter((n) => n > 1 && n < total);
        daftar.push(1);
        if (tengah.length > 0 && tengah[0] > 2) daftar.push('...');
        daftar.push(...tengah);
        if (tengah.length > 0 && tengah[tengah.length - 1] < total - 1) daftar.push('...');
        daftar.push(total);
    }

    const kelasNomor = (n: number) =>
        n === aktif
            ? 'inline-flex min-w-9 items-center justify-center rounded-md bg-gradient-to-r from-teal-600 to-cyan-600 px-2.5 py-2 text-sm font-semibold text-white shadow-md shadow-teal-600/40'
            : 'inline-flex min-w-9 items-center justify-center rounded-md border border-stone-300 bg-white px-2.5 py-2 text-sm text-stone-700 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700';

    const tombolArah = (
        arah: 'pertama' | 'sebelumnya' | 'berikutnya' | 'terakhir',
        target: number,
        nonaktif: boolean,
    ) => {
        const ikon = {
            pertama: 'fa-angles-left',
            sebelumnya: 'fa-chevron-left',
            berikutnya: 'fa-chevron-right',
            terakhir: 'fa-angles-right',
        }[arah];
        return (
            <button
                type="button"
                disabled={nonaktif}
                onClick={() => onPilih(target)}
                aria-label={arah}
                title={arah}
                className="inline-flex min-w-9 cursor-pointer items-center justify-center rounded-md border border-stone-300 bg-white px-2.5 py-2 text-sm text-stone-700 shadow-sm transition-colors hover:bg-stone-50 disabled:cursor-not-allowed disabled:border-stone-200 disabled:bg-white disabled:text-stone-300 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700 dark:disabled:border-stone-800 dark:disabled:bg-stone-900 dark:disabled:text-stone-600"
            >
                <i className={`fa-solid ${ikon} text-xs`} aria-hidden="true" />
            </button>
        );
    };

    return (
        <span className="flex items-center gap-1.5">
            {tombolArah('pertama', 1, aktif <= 1)}
            {tombolArah('sebelumnya', Math.max(1, aktif - 1), aktif <= 1)}
            {daftar.map((n, i) =>
                n === '...' ? (
                    <span key={`titik-${i}`} className="px-1 text-stone-400" aria-hidden="true">
                        …
                    </span>
                ) : (
                    <button
                        key={n}
                        type="button"
                        onClick={() => onPilih(n)}
                        aria-current={n === aktif ? 'page' : undefined}
                        className={kelasNomor(n)}
                    >
                        {n}
                    </button>
                ),
            )}
            {tombolArah('berikutnya', Math.min(total, aktif + 1), aktif >= total)}
            {tombolArah('terakhir', total, aktif >= total)}
        </span>
    );
}

/** Pesan flash sukses/galat + status sesi sebagai toast kanan atas (auto-hilang 5 detik). */
export function Flash() {
    const { flash, status, tampilan } = usePage<SharedProps>().props;
    const pesan = flash?.success ?? status;
    const labelTutup = kamus[tampilan.bahasa].galatTutup;
    if (flash?.error) {
        return <ToastFlash key={`galat:${flash.error}`} pesan={flash.error} jenis="galat" labelTutup={labelTutup} />;
    }
    if (pesan) {
        return <ToastFlash key={`sukses:${pesan}`} pesan={pesan} jenis="sukses" labelTutup={labelTutup} />;
    }
    return null;
}
