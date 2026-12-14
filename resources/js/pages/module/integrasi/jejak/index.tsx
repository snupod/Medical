import { router, usePage } from '@inertiajs/react';
import { Fragment, useState } from 'react';

import { kamus } from '../../../../bahasa';
import { Flash, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface BarisJejak {
    id: number;
    sistem: string;
    endpoint: string | null;
    metode: string;
    headers: unknown;
    request: unknown;
    response: unknown;
    kode_http: number | null;
    durasi_ms: number | null;
    ip_asal: string | null;
    user_input: string | null;
    created_at: string | null;
}

interface Props {
    daftar: Paged<BarisJejak>;
    saring: { sistem: string | null };
}

const PILIHAN_SISTEM = ['', 'bpjs-antrean-pcare', 'vclaim', 'satusehat', 'kemkes', 'inacbg'];

export default function Jejak(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const daftar = props.daftar;
    const [sistem, setSistem] = useState(props.saring?.sistem ?? '');
    const [terbukaId, setTerbukaId] = useState<number | null>(null);

    const kelasKode = (kode: number | null) =>
        kode !== null && kode >= 200 && kode < 300
            ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
            : kode !== null && kode >= 400
              ? 'bg-red-50 text-red-700 dark:bg-red-950/40 dark:text-red-200'
              : 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300';

    const bukaHalaman = (halaman: number) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (sistem) kueri.sistem = sistem;
        router.get('/integrasi/jejak-bridging', kueri, { preserveScroll: true, preserveState: true });
    };

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                        <i className="fa-solid fa-list-check text-teal-600" aria-hidden="true" />
                        {s.jejakBridging}
                    </h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {daftar.total} {s.jejakBridging}
                    </p>
                </div>
                <form
                    className="flex gap-2"
                    onSubmit={(e) => {
                        e.preventDefault();
                        bukaHalaman(1);
                    }}
                >
                    <select
                        value={sistem}
                        onChange={(e) => setSistem(e.target.value)}
                        aria-label={s.sistem}
                        className="w-auto rounded-lg border border-stone-300 bg-white px-3 py-2 text-sm shadow-sm dark:border-stone-700 dark:bg-stone-900"
                    >
                        {PILIHAN_SISTEM.map((pilihan) => (
                            <option key={pilihan || 'semua'} value={pilihan}>
                                {pilihan === '' ? s.semua : pilihan}
                            </option>
                        ))}
                    </select>
                    <button
                        type="submit"
                        className="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-stone-300 bg-white px-3.5 py-2 text-sm font-medium text-stone-700 shadow-sm transition-colors hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                    >
                        <i className="fa-solid fa-filter" aria-hidden="true" />
                        {s.filter}
                    </button>
                </form>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.waktu}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.sistem}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.endpoint}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.metode}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kodeHttp}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.detail}
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {daftar.data.map((row) => (
                            <Fragment key={row.id}>
                                <tr
                                    key={row.id}
                                    className="cursor-pointer border-b border-stone-100 transition-colors hover:bg-stone-50 dark:border-stone-800 dark:hover:bg-stone-800/60"
                                    onClick={() => setTerbukaId(terbukaId === row.id ? null : row.id)}
                                >
                                    <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">
                                        {row.created_at ?? '—'}
                                    </td>
                                    <td className="px-4 py-3 font-medium whitespace-nowrap">{row.sistem}</td>
                                    <td className="max-w-xs truncate px-4 py-3 font-mono text-xs">
                                        {row.endpoint ?? '—'}
                                    </td>
                                    <td className="px-4 py-3 text-center font-mono text-xs whitespace-nowrap">
                                        {row.metode}
                                    </td>
                                    <td className="px-4 py-3 text-center whitespace-nowrap">
                                        <span
                                            className={`inline-flex items-center rounded-full px-2.5 py-1 font-mono text-xs font-medium ${kelasKode(row.kode_http)}`}
                                        >
                                            {row.kode_http ?? '—'}
                                        </span>
                                    </td>
                                    <td className="px-4 py-3 text-right whitespace-nowrap">
                                        <i
                                            className={`fa-solid fa-chevron-${terbukaId === row.id ? 'up' : 'down'} text-stone-400`}
                                            aria-hidden="true"
                                        />
                                    </td>
                                </tr>
                                {terbukaId === row.id ? (
                                    <tr
                                        key={`${row.id}-detail`}
                                        className="border-b border-stone-100 bg-stone-50 dark:border-stone-800 dark:bg-stone-800/50"
                                    >
                                        <td colSpan={6} className="px-4 py-3">
                                            <div className="grid gap-3 lg:grid-cols-2">
                                                <div>
                                                    <p className="mb-1 text-xs font-semibold tracking-wide text-stone-500 uppercase">
                                                        Request
                                                    </p>
                                                    <pre className="max-h-56 overflow-auto rounded-md bg-stone-900 p-3 font-mono text-[11px] text-stone-100">
                                                        {JSON.stringify(row.request, null, 2) ?? '—'}
                                                    </pre>
                                                </div>
                                                <div>
                                                    <p className="mb-1 text-xs font-semibold tracking-wide text-stone-500 uppercase">
                                                        Response
                                                    </p>
                                                    <pre className="max-h-56 overflow-auto rounded-md bg-stone-900 p-3 font-mono text-[11px] text-stone-100">
                                                        {JSON.stringify(row.response, null, 2) ?? '—'}
                                                    </pre>
                                                </div>
                                            </div>
                                            <p className="mt-2 font-mono text-[11px] text-stone-500">
                                                {row.durasi_ms !== null ? `${row.durasi_ms} ms` : ''} ·{' '}
                                                {row.ip_asal ?? ''} · {row.user_input ?? ''}
                                            </p>
                                        </td>
                                    </tr>
                                ) : null}
                            </Fragment>
                        ))}
                        {daftar.data.length === 0 ? (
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
                        {s.halaman} {daftar.current_page} {s.dari} {daftar.last_page}
                    </span>
                    <NomorHalaman aktif={daftar.current_page} total={daftar.last_page} onPilih={bukaHalaman} />
                </div>
            </section>
        </AppLayout>
    );
}
