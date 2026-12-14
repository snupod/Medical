import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

export interface BarisOrderLab {
    id: number;
    nomor: string;
    tanggal: string;
    status: string;
    cito: boolean;
    icd10: string | null;
    catatan: string | null;
    pasien: { id: number; nama: string; no_rm: string } | null;
    pendaftaran: { id: number; nomor_register: string; tanggal_kujungan: string } | null;
}

interface Props {
    orders: Paged<BarisOrderLab>;
    filters: { status: string; cari: string };
}

const STATUS_LAB = ['draft', 'dikirim', 'sedang_diproses', 'selesai', 'dibatalkan'];

export default function LaboratoriumDaftar(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { orders, filters } = props;
    const [status, setStatus] = useState(filters.status);
    const [cari, setCari] = useState(filters.cari);
    const bolehOrder = page.props.auth.permissions.includes('lab.order');

    const saring = (baruStatus = status, baruCari = cari, halaman = 1) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (baruStatus) kueri.status = baruStatus;
        if (baruCari.trim()) kueri.cari = baruCari.trim();
        router.get('/pelayanan-penunjang/laboratorium', kueri, {
            preserveState: true,
            preserveScroll: true,
            replace: true,
        });
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.orderLab}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {s.halamanDari
                            .replace('{a}', String(orders.current_page))
                            .replace('{b}', String(orders.last_page))
                            .replace('{n}', String(orders.total))}
                    </p>
                </div>
                {bolehOrder ? (
                    <Link
                        href="/pelayanan-penunjang/laboratorium/create"
                        className="inline-flex items-center justify-center gap-2 rounded-md bg-brand px-4 py-2 text-sm font-medium text-white shadow-sm hover:bg-brand-dark"
                    >
                        <i className="fa-solid fa-plus" aria-hidden="true" />
                        {s.orderBaru}
                    </Link>
                ) : null}
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <input
                        value={cari}
                        onChange={(e) => setCari(e.target.value)}
                        onKeyDown={(e) => {
                            if (e.key === 'Enter') saring();
                        }}
                        placeholder={s.cariUmum}
                        aria-label={s.cariUmum}
                        className={`${inputCls} max-w-xs`}
                    />
                    <label className="flex items-center gap-2 text-xs font-medium text-stone-500">
                        {s.status}
                        <select
                            value={status}
                            onChange={(e) => {
                                setStatus(e.target.value);
                                saring(e.target.value);
                            }}
                            className={`${inputCls} w-auto`}
                        >
                            <option value="">{s.semua}</option>
                            {STATUS_LAB.map((st) => (
                                <option key={st} value={st}>
                                    {st.replaceAll('_', ' ')}
                                </option>
                            ))}
                        </select>
                    </label>
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[15%]" />
                        <col className="w-[11%]" />
                        <col className="w-[24%]" />
                        <col className="w-[15%]" />
                        <col className="w-[13%]" />
                        <col className="w-[10%]" />
                        <col className="w-[12%]" />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.nomorOrder}</th>
                            <th className={th}>{s.tanggal}</th>
                            <th className={th}>{s.pasien}</th>
                            <th className={th}>{s.nomorRegister}</th>
                            <th className={th}>{s.icd10}</th>
                            <th className={th}>{s.status}</th>
                            <th className={`${th} text-right`}>{s.aksi}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {orders.data.map((o) => (
                            <tr
                                key={o.id}
                                className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-3 py-3 font-mono text-xs break-all">
                                    {o.nomor}
                                    {o.cito ? (
                                        <span className="ml-1.5 rounded bg-red-50 px-1.5 py-0.5 text-[10px] font-semibold text-red-700 dark:bg-red-950/40 dark:text-red-200">
                                            CITO
                                        </span>
                                    ) : null}
                                </td>
                                <td className="px-3 py-3 whitespace-nowrap">{o.tanggal.slice(0, 10)}</td>
                                <td className="px-3 py-3 break-words">
                                    {o.pasien ? `${o.pasien.nama} (${o.pasien.no_rm})` : '—'}
                                </td>
                                <td className="px-3 py-3 font-mono text-xs break-all">
                                    {o.pendaftaran?.nomor_register ?? '—'}
                                </td>
                                <td className="px-3 py-3 font-mono text-xs">{o.icd10 || '—'}</td>
                                <td className="px-3 py-3">{o.status.replaceAll('_', ' ')}</td>
                                <td className="px-3 py-3 text-right">
                                    <Link
                                        href={`/pelayanan-penunjang/laboratorium/${o.id}`}
                                        className="inline-flex items-center gap-1 rounded-md border border-stone-300 bg-white px-2 py-1 text-[11px] font-medium text-stone-700 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                    >
                                        <i className="fa-solid fa-eye" aria-hidden="true" />
                                        {s.detailLabel}
                                    </Link>
                                </td>
                            </tr>
                        ))}
                        {orders.data.length === 0 ? (
                            <tr>
                                <td colSpan={7} className="px-4 py-10 text-center text-stone-500">
                                    {s.belumAdaData}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {s.halamanDari
                            .replace('{a}', String(orders.current_page))
                            .replace('{b}', String(orders.last_page))
                            .replace('{n}', String(orders.total))}
                    </span>
                    <NomorHalaman
                        aktif={orders.current_page}
                        total={orders.last_page}
                        onPilih={(n) => saring(status, cari, n)}
                    />
                </div>
            </section>
        </AppLayout>
    );
}
