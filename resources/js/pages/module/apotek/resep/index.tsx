import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import { LencanaStatus, thCls } from '../../../../components/Keuangan';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface PasienRingkas {
    id: number;
    nama: string;
    no_rm: string;
}

interface BarisResep {
    id: number;
    episode_type: string;
    episode_id: number | null;
    status: string;
    formularium: number;
    tanggal: string;
    pasien: PasienRingkas | null;
    jumlah_item: number;
}

interface Props {
    reseps: Paged<BarisResep>;
    filters: { status: string | null; episode_id: number };
}

const STATUS = ['draf', 'diverifikasi', 'dibatalkan'];

export default function Resep(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const bolehBuat = page.props.auth.permissions.includes('apotek.resep_create');
    const { reseps, filters } = props;
    const [status, setStatus] = useState(filters.status ?? '');

    const saring = (halaman = 1) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (status) kueri.status = status;
        router.get('/apotek/resep', kueri, { preserveState: true, preserveScroll: true, replace: true });
    };

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.resepApotek}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {s.halamanDari
                            .replace('{a}', String(reseps.current_page))
                            .replace('{b}', String(reseps.last_page))
                            .replace('{n}', String(reseps.total))}
                    </p>
                </div>
                {bolehBuat ? (
                    <Link href="/apotek/resep/create" className={btnPrimary}>
                        <i className="fa-solid fa-plus" aria-hidden="true" />
                        {s.buatResep}
                    </Link>
                ) : null}
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <label className="flex items-center gap-2 text-xs font-medium text-stone-500">
                        {s.status}
                        <select
                            value={status}
                            onChange={(e) => setStatus(e.target.value)}
                            className={`${inputCls} w-auto`}
                        >
                            <option value="">{s.semua}</option>
                            {STATUS.map((st) => (
                                <option key={st} value={st}>
                                    {st}
                                </option>
                            ))}
                        </select>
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
                                <th className={thCls}>{s.pasien}</th>
                                <th className={`${thCls} text-right`}>{s.jumlahItem}</th>
                                <th className={thCls}>{s.formularium}</th>
                                <th className={thCls}>{s.status}</th>
                                <th className={`${thCls} text-right`}>{s.aksi}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {reseps.data.map((r) => (
                                <tr
                                    key={r.id}
                                    className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                >
                                    <td className="px-3 py-3 whitespace-nowrap">{r.tanggal}</td>
                                    <td className="px-3 py-3">
                                        {r.pasien ? (
                                            <>
                                                {r.pasien.nama}
                                                <span className="block text-xs text-stone-500">{r.pasien.no_rm}</span>
                                            </>
                                        ) : (
                                            '—'
                                        )}
                                    </td>
                                    <td className="px-3 py-3 text-right">{r.jumlah_item}</td>
                                    <td className="px-3 py-3">F{r.formularium}</td>
                                    <td className="px-3 py-3">
                                        <LencanaStatus status={r.status} />
                                    </td>
                                    <td className="px-3 py-3 text-right whitespace-nowrap">
                                        <Link href={`/apotek/resep/${r.id}`} className={btnSecondary}>
                                            {s.detailLabel}
                                        </Link>
                                    </td>
                                </tr>
                            ))}
                            {reseps.data.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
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
                            .replace('{a}', String(reseps.current_page))
                            .replace('{b}', String(reseps.last_page))
                            .replace('{n}', String(reseps.total))}
                    </span>
                    <NomorHalaman aktif={reseps.current_page} total={reseps.last_page} onPilih={(n) => saring(n)} />
                </div>
            </section>
        </AppLayout>
    );
}
