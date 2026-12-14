import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface BarisVisite {
    id: number;
    pendaftaran_id: number | null;
    pasien_id: number | null;
    dokter_id: number;
    dokter: string | null;
    pasien: string | null;
    tanggal: string;
    jam: string | null;
    catatan: string | null;
    status: string;
}

interface DokterRingkas {
    id: number;
    nama: string;
}

interface Props {
    daftar: Paged<BarisVisite>;
    dokters: DokterRingkas[];
    filter: { tanggal: string; q: string };
}

export default function Visite(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { daftar, dokters, filter } = props;
    const bolehCatat = page.props.auth.permissions.includes('visite.catat');

    const [tanggal, setTanggal] = useState(filter.tanggal);
    const [q, setQ] = useState(filter.q);
    const [catatTerbuka, setCatatTerbuka] = useState(false);

    const saring = (halaman = 1) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (tanggal) kueri.tanggal = tanggal;
        if (q.trim()) kueri.q = q.trim();
        router.get('/visite', kueri, { preserveState: true, preserveScroll: true, replace: true });
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.visite}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {s.halamanDari
                            .replace('{a}', String(daftar.current_page))
                            .replace('{b}', String(daftar.last_page))
                            .replace('{n}', String(daftar.total))}
                    </p>
                </div>
                {bolehCatat ? (
                    <button type="button" className={btnPrimary} onClick={() => setCatatTerbuka(true)}>
                        <i className="fa-solid fa-plus" aria-hidden="true" />
                        {s.catatVisite}
                    </button>
                ) : null}
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <label className="flex items-center gap-2 text-xs font-medium text-stone-500">
                        {s.tanggal}
                        <input
                            type="date"
                            value={tanggal}
                            onChange={(e) => {
                                setTanggal(e.target.value);
                            }}
                            onBlur={() => saring()}
                            className={`${inputCls} w-auto`}
                        />
                    </label>
                    <div className="relative w-full max-w-xs">
                        <input
                            value={q}
                            onChange={(e) => setQ(e.target.value)}
                            onKeyDown={(e) => {
                                if (e.key === 'Enter') saring();
                            }}
                            placeholder={s.dokter}
                            aria-label={s.dokter}
                            className={inputCls}
                        />
                    </div>
                    <button type="button" className={btnSecondary} onClick={() => saring()}>
                        {s.tombolCari}
                    </button>
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[14%]" />
                        <col className="w-[10%]" />
                        <col className="w-[20%]" />
                        <col className="w-[20%]" />
                        <col className="w-[16%]" />
                        <col className="w-[12%]" />
                        <col className="w-[8%]" />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.tanggal}</th>
                            <th className={th}>{s.jam}</th>
                            <th className={th}>{s.dokter}</th>
                            <th className={th}>{s.pasien}</th>
                            <th className={th}>{s.catatan}</th>
                            <th className={th}>{s.status}</th>
                            <th className={`${th} text-right`}>{s.aksi}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {daftar.data.map((v) => (
                            <tr
                                key={v.id}
                                className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-3 py-3 whitespace-nowrap">{v.tanggal}</td>
                                <td className="px-3 py-3 whitespace-nowrap">{v.jam?.slice(0, 5) ?? '—'}</td>
                                <td className="px-3 py-3 break-words">{v.dokter ?? '—'}</td>
                                <td className="px-3 py-3 break-words">{v.pasien ?? '—'}</td>
                                <td className="px-3 py-3 break-words">{v.catatan || '—'}</td>
                                <td className="px-3 py-3">
                                    <span
                                        className={`inline-flex rounded-full px-2 py-0.5 text-[11px] font-medium ${
                                            v.status === 'selesai'
                                                ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
                                                : v.status === 'batal'
                                                  ? 'bg-red-50 text-red-700 dark:bg-red-950/40 dark:text-red-200'
                                                  : 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200'
                                        }`}
                                    >
                                        {v.status}
                                    </span>
                                </td>
                                <td className="px-3 py-3 text-right">
                                    {bolehCatat && v.status === 'terjadwal' ? (
                                        <span className="flex justify-end gap-1.5">
                                            <button
                                                type="button"
                                                className={btnSecondary}
                                                onClick={() =>
                                                    router.post(`/visite/${v.id}/selesai`, {}, { preserveScroll: true })
                                                }
                                            >
                                                {s.selesaiVisite}
                                            </button>
                                            <button
                                                type="button"
                                                className="inline-flex items-center justify-center gap-2 rounded-md border border-red-300 bg-white px-4 py-2 text-sm font-medium text-red-700 shadow-sm hover:bg-red-50 dark:border-red-900 dark:bg-stone-800 dark:hover:bg-red-950/40"
                                                onClick={() =>
                                                    router.post(`/visite/${v.id}/batal`, {}, { preserveScroll: true })
                                                }
                                            >
                                                {s.batalVisite}
                                            </button>
                                        </span>
                                    ) : (
                                        '—'
                                    )}
                                </td>
                            </tr>
                        ))}
                        {daftar.data.length === 0 ? (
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
                            .replace('{a}', String(daftar.current_page))
                            .replace('{b}', String(daftar.last_page))
                            .replace('{n}', String(daftar.total))}
                    </span>
                    <NomorHalaman aktif={daftar.current_page} total={daftar.last_page} onPilih={(n) => saring(n)} />
                </div>
            </section>

            {catatTerbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setCatatTerbuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.catatVisite}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-lg flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.catatVisite}</h2>
                            <button
                                type="button"
                                onClick={() => setCatatTerbuka(false)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <Form
                            action="/visite"
                            method="post"
                            className="flex min-h-0 flex-col"
                            onSuccess={() => setCatatTerbuka(false)}
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                                        <Field label={s.dokter} error={errors.dokter_id}>
                                            <select name="dokter_id" required defaultValue="" className={inputCls}>
                                                <option value="">{s.pilih}</option>
                                                {dokters.map((d) => (
                                                    <option key={d.id} value={d.id}>
                                                        {d.nama}
                                                    </option>
                                                ))}
                                            </select>
                                        </Field>
                                        <Field label={s.tanggal} error={errors.tanggal}>
                                            <input
                                                name="tanggal"
                                                type="date"
                                                required
                                                defaultValue={filter.tanggal}
                                                className={inputCls}
                                            />
                                        </Field>
                                        <Field label={s.jam} error={errors.jam}>
                                            <input name="jam" type="time" className={inputCls} />
                                        </Field>
                                        <Field label={s.catatan} error={errors.catatan}>
                                            <input name="catatan" className={inputCls} />
                                        </Field>
                                    </div>
                                    <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                                        <button
                                            type="button"
                                            className={btnSecondary}
                                            onClick={() => setCatatTerbuka(false)}
                                        >
                                            {s.batal}
                                        </button>
                                        <button type="submit" className={btnPrimary} disabled={processing}>
                                            {processing ? s.menyimpan : s.simpan}
                                        </button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}
