import { router, usePage } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnSecondary, Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface BarisKeluar {
    id: number;
    kode_request: string;
    nama_klinik: string;
    tanggal_request: string;
    kode_obat_alkes: string;
    nama_obat_alkes: string;
    harga_dasar: string;
    qty: number;
    tanggal_terima_obat: string;
    expired: string | null;
}

interface Paginasi {
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
}

interface Props {
    title: string;
    dataBarangKeluar: BarisKeluar[];
    pagination: Paginasi;
    filters: { search: string; per_page: number };
}

export default function DataBarangKeluar(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const paginasi = props.pagination;

    const [kata, setKata] = useState(props.filters.search);
    const [perHalaman, setPerHalaman] = useState(props.filters.per_page);
    const timer = useRef<number | null>(null);

    const buka = (halaman: number, cari = kata, per = perHalaman) => {
        const kueri: Record<string, string | number> = { page: halaman, per_page: per };
        if (cari.trim()) kueri.search = cari.trim();
        router.get('/gudang/data-barang-keluar', kueri, { preserveScroll: true, preserveState: true });
    };

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{props.title}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {paginasi.total} {s.barang}
                    </p>
                </div>
                <div className="flex items-center gap-2">
                    <label className="flex items-center gap-2 text-xs font-medium whitespace-nowrap text-stone-500">
                        {s.barisPerHalaman}
                        <select
                            value={perHalaman}
                            onChange={(e) => {
                                const per = Number(e.target.value);
                                setPerHalaman(per);
                                buka(1, kata, per);
                            }}
                            aria-label={s.barisPerHalaman}
                            className={`${inputCls} w-auto`}
                        >
                            {[10, 25, 50, 100].map((n) => (
                                <option key={n} value={n}>
                                    {n}
                                </option>
                            ))}
                        </select>
                    </label>
                    <div className="relative">
                        <i
                            className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-base text-stone-400"
                            aria-hidden="true"
                        />
                        <input
                            value={kata}
                            onChange={(e) => {
                                const nilai = e.target.value;
                                setKata(nilai);
                                if (timer.current !== null) window.clearTimeout(timer.current);
                                timer.current = window.setTimeout(() => buka(1, nilai), 300);
                            }}
                            placeholder={s.cari}
                            aria-label={s.cari}
                            className={inputCls}
                            style={{ paddingLeft: '2.25rem' }}
                        />
                    </div>
                    <button type="button" className={btnSecondary} onClick={() => buka(paginasi.current_page)}>
                        <i className="fa-solid fa-rotate" aria-hidden="true" />
                        {s.muatUlang}
                    </button>
                </div>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kodeRequest}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.namaKlinik}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.barang}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                Qty
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tanggal}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kadaluarsa}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.dataBarangKeluar.map((row) => (
                            <tr key={row.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{row.kode_request}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{row.nama_klinik}</td>
                                <td className="px-4 py-3 whitespace-nowrap">
                                    <span className="font-mono text-xs">{row.kode_obat_alkes}</span> ·{' '}
                                    {row.nama_obat_alkes}
                                </td>
                                <td className="px-4 py-3 text-center">{row.qty}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{row.tanggal_request}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{row.expired ?? '—'}</td>
                            </tr>
                        ))}
                        {props.dataBarangKeluar.length === 0 ? (
                            <tr>
                                <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {s.halaman} {paginasi.current_page} {s.dari} {paginasi.last_page}
                    </span>
                    <NomorHalaman aktif={paginasi.current_page} total={paginasi.last_page} onPilih={(h) => buka(h)} />
                </div>
            </section>
        </AppLayout>
    );
}
