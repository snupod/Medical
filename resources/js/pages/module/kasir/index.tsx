import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnSecondary, Flash, inputCls, NomorHalaman } from '../../../components/Controls';
import { rupiah, thCls } from '../../../components/Keuangan';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface BarisKasir {
    id: number;
    kode_faktur: string;
    no_rawat: string | null;
    no_rm: string;
    nama: string;
    poli: string;
    penjamin: string;
    tanggal: string;
    total: number;
    kembalian: number;
}

interface Props {
    kasirData: Paged<BarisKasir>;
    filters: {
        search_rm: string | null;
        start_date: string | null;
        end_date: string | null;
        per_page: number | null;
    };
}

export default function Kasir(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { kasirData, filters } = props;

    const [searchRm, setSearchRm] = useState(filters.search_rm ?? '');
    const [mulai, setMulai] = useState(filters.start_date ?? '');
    const [akhir, setAkhir] = useState(filters.end_date ?? '');

    const saring = (halaman = 1) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (searchRm.trim()) kueri.search_rm = searchRm.trim();
        if (mulai) kueri.start_date = mulai;
        if (akhir) kueri.end_date = akhir;
        if (filters.per_page) kueri.per_page = filters.per_page;
        router.get('/kasir', kueri, { preserveState: true, preserveScroll: true, replace: true });
    };

    return (
        <AppLayout>
            <Flash />
            <div>
                <h1 className="mt-2 text-2xl font-bold">{s.transaksiKasir}</h1>
                <p className="mt-1 text-sm text-stone-500">
                    {s.halamanDari
                        .replace('{a}', String(kasirData.current_page))
                        .replace('{b}', String(kasirData.last_page))
                        .replace('{n}', String(kasirData.total))}
                </p>
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <div className="relative w-full max-w-xs">
                        <input
                            value={searchRm}
                            onChange={(e) => setSearchRm(e.target.value)}
                            onKeyDown={(e) => {
                                if (e.key === 'Enter') saring();
                            }}
                            placeholder={s.nomorRm}
                            aria-label={s.nomorRm}
                            className={inputCls}
                        />
                    </div>
                    <label className="flex items-center gap-2 text-xs font-medium text-stone-500">
                        {s.mulai}
                        <input
                            type="date"
                            value={mulai}
                            onChange={(e) => setMulai(e.target.value)}
                            className={`${inputCls} w-auto`}
                        />
                    </label>
                    <label className="flex items-center gap-2 text-xs font-medium text-stone-500">
                        {s.tanggalAkhir}
                        <input
                            type="date"
                            value={akhir}
                            onChange={(e) => setAkhir(e.target.value)}
                            className={`${inputCls} w-auto`}
                        />
                    </label>
                    <button type="button" className={btnSecondary} onClick={() => saring()}>
                        {s.tombolCari}
                    </button>
                </div>
                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={thCls}>{s.tanggal}</th>
                                <th className={thCls}>{s.kodeFaktur}</th>
                                <th className={thCls}>{s.nomorRm}</th>
                                <th className={thCls}>{s.pasien}</th>
                                <th className={thCls}>{s.poli}</th>
                                <th className={thCls}>{s.penjamin}</th>
                                <th className={`${thCls} text-right`}>{s.totalSeluruh}</th>
                                <th className={`${thCls} text-right`}>{s.kembalian}</th>
                                <th className={`${thCls} text-right`}>{s.aksi}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {kasirData.data.map((k) => (
                                <tr
                                    key={k.id}
                                    className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-3 py-3 whitespace-nowrap">{k.tanggal}</td>
                                    <td className="px-3 py-3 font-medium whitespace-nowrap">{k.kode_faktur}</td>
                                    <td className="px-3 py-3 whitespace-nowrap">{k.no_rm}</td>
                                    <td className="px-3 py-3">{k.nama}</td>
                                    <td className="px-3 py-3">{k.poli}</td>
                                    <td className="px-3 py-3">{k.penjamin}</td>
                                    <td className="px-3 py-3 text-right whitespace-nowrap">{rupiah(k.total)}</td>
                                    <td className="px-3 py-3 text-right whitespace-nowrap">{rupiah(k.kembalian)}</td>
                                    <td className="px-3 py-3 text-right whitespace-nowrap">
                                        <span className="inline-flex gap-2">
                                            <Link
                                                href={`/kasir/pembayaran/${encodeURIComponent(k.kode_faktur)}`}
                                                className={btnSecondary}
                                            >
                                                {s.pembayaranKasir}
                                            </Link>
                                            <a
                                                href={`/kasir/${encodeURIComponent(k.kode_faktur)}/cetak`}
                                                target="_blank"
                                                rel="noreferrer"
                                                className={btnSecondary}
                                            >
                                                Cetak
                                            </a>
                                        </span>
                                    </td>
                                </tr>
                            ))}
                            {kasirData.data.length === 0 ? (
                                <tr>
                                    <td colSpan={9} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </div>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {s.halamanDari
                            .replace('{a}', String(kasirData.current_page))
                            .replace('{b}', String(kasirData.last_page))
                            .replace('{n}', String(kasirData.total))}
                    </span>
                    <NomorHalaman
                        aktif={kasirData.current_page}
                        total={kasirData.last_page}
                        onPilih={(n) => saring(n)}
                    />
                </div>
            </section>
        </AppLayout>
    );
}
