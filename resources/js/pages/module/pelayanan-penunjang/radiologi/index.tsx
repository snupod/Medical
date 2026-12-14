import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface BarisOrderRadiologi {
    id: number;
    episode_type: string;
    episode_id: number | null;
    pasien_id: number | null;
    pendaftaran_id: number | null;
    dokter_id: number | null;
    modality: string | null;
    prioritas: string;
    tanggal: string;
    target_baca: string | null;
    status: string;
    hamil: boolean | null;
    berat_badan_kg: number | null;
    catatan: string | null;
    pasien: { id: number; nama: string; no_rm: string } | null;
    items: { id: number; nama_pemeriksaan: string }[];
}

interface Props {
    orders: Paged<BarisOrderRadiologi>;
    filters: { status: string; prioritas: string; episode_id: number };
    antreanTerlambat: number;
}

export default function RadiologiDaftar(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { orders, filters, antreanTerlambat } = props;
    const [status, setStatus] = useState(filters.status);
    const [prioritas, setPrioritas] = useState(filters.prioritas);
    const bolehOrder = page.props.auth.permissions.includes('radiologi.order');

    const saring = (baruStatus = status, baruPrioritas = prioritas, halaman = 1) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (baruStatus) kueri.status = baruStatus;
        if (baruPrioritas) kueri.prioritas = baruPrioritas;
        if (filters.episode_id) kueri.episode_id = filters.episode_id;
        router.get('/pelayanan-penunjang/radiologi', kueri, {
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
                    <h1 className="mt-2 text-2xl font-bold">{s.orderRadiologi}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {s.halamanDari
                            .replace('{a}', String(orders.current_page))
                            .replace('{b}', String(orders.last_page))
                            .replace('{n}', String(orders.total))}
                        {antreanTerlambat > 0 ? (
                            <span className="ml-2 rounded bg-red-50 px-2 py-0.5 text-xs font-semibold text-red-700 dark:bg-red-950/40 dark:text-red-200">
                                {s.antreanTerlambat}: {antreanTerlambat}
                            </span>
                        ) : null}
                    </p>
                </div>
                {bolehOrder ? (
                    <Link
                        href="/pelayanan-penunjang/radiologi/create"
                        className="inline-flex items-center justify-center gap-2 rounded-md bg-brand px-4 py-2 text-sm font-medium text-white shadow-sm hover:bg-brand-dark"
                    >
                        <i className="fa-solid fa-plus" aria-hidden="true" />
                        {s.orderBaru}
                    </Link>
                ) : null}
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <label className="flex items-center gap-2 text-xs font-medium text-stone-500">
                        {s.status}
                        <input
                            value={status}
                            onChange={(e) => {
                                setStatus(e.target.value);
                                saring(e.target.value);
                            }}
                            className={`${inputCls} w-40`}
                        />
                    </label>
                    <label className="flex items-center gap-2 text-xs font-medium text-stone-500">
                        {s.priority}
                        <select
                            value={prioritas}
                            onChange={(e) => {
                                setPrioritas(e.target.value);
                                saring(status, e.target.value);
                            }}
                            className={`${inputCls} w-auto`}
                        >
                            <option value="">{s.semua}</option>
                            {['rutin', 'segera', 'darurat'].map((p) => (
                                <option key={p} value={p}>
                                    {p}
                                </option>
                            ))}
                        </select>
                    </label>
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[8%]" />
                        <col className="w-[11%]" />
                        <col className="w-[22%]" />
                        <col className="w-[24%]" />
                        <col className="w-[11%]" />
                        <col className="w-[12%]" />
                        <col className="w-[12%]" />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>#</th>
                            <th className={th}>{s.tanggal}</th>
                            <th className={th}>{s.pasien}</th>
                            <th className={th}>{s.radiologi}</th>
                            <th className={th}>{s.priority}</th>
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
                                <td className="px-3 py-3 font-mono text-xs">{o.id}</td>
                                <td className="px-3 py-3 whitespace-nowrap">{o.tanggal.slice(0, 10)}</td>
                                <td className="px-3 py-3 break-words">
                                    {o.pasien ? `${o.pasien.nama} (${o.pasien.no_rm})` : '—'}
                                </td>
                                <td className="px-3 py-3 break-words">
                                    {o.items.map((i) => i.nama_pemeriksaan).join(', ') || '—'}
                                    {o.modality ? (
                                        <span className="block text-xs text-stone-500">{o.modality}</span>
                                    ) : null}
                                </td>
                                <td className="px-3 py-3">{o.prioritas}</td>
                                <td className="px-3 py-3">{o.status.replaceAll('_', ' ')}</td>
                                <td className="px-3 py-3 text-right">
                                    <Link
                                        href={`/pelayanan-penunjang/radiologi/${o.id}`}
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
                        onPilih={(n) => saring(status, prioritas, n)}
                    />
                </div>
            </section>
        </AppLayout>
    );
}
