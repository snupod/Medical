import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, Field, Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface BarisLisensi {
    id: number;
    jenis: string;
    nomor: string;
    penerbit: string | null;
    mulai: string | null;
    berakhir: string | null;
    catatan: string | null;
    dokter: string | null;
    dokter_kode: string | null;
}

interface Peringatan {
    id: number;
    jenis: string;
    nomor: string;
    dokter: string | null;
    berakhir: string | null;
    aktif: boolean;
}

interface DokterPilihan {
    id: number;
    nama: string;
    kode: string | null;
}

interface Props {
    lisensis: Paged<BarisLisensi>;
    berakhirDalam: Peringatan[];
    dokters: DokterPilihan[];
}

export default function Lisensi(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const daftar = props.lisensis;

    const [dokterFilter, setDokterFilter] = useState('');
    const form = useForm({
        dokter_id: '',
        jenis: 'str',
        nomor: '',
        penerbit: '',
        mulai: '',
        berakhir: '',
        catatan: '',
    });

    const kirim = () => {
        form.transform((d) => ({
            ...d,
            dokter_id: Number(d.dokter_id),
            penerbit: d.penerbit || undefined,
            mulai: d.mulai || undefined,
            berakhir: d.berakhir || undefined,
            catatan: d.catatan || undefined,
        }));
        form.post('/sdm/lisensi', { preserveScroll: true, onSuccess: () => form.reset() });
    };

    const bukaHalaman = (halaman: number) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (dokterFilter) kueri.dokter_id = dokterFilter;
        router.get('/sdm/lisensi', kueri, { preserveScroll: true, preserveState: true });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.lisensi}</h1>

            {props.berakhirDalam.length > 0 ? (
                <section className="mt-4 rounded-lg border border-amber-200 bg-amber-50 p-4 dark:border-amber-900 dark:bg-amber-950/30">
                    <h2 className="flex items-center gap-2 text-sm font-semibold text-amber-800 dark:text-amber-200">
                        <i className="fa-solid fa-bell" aria-hidden="true" />
                        {s.peringatanLisensi} ({props.berakhirDalam.length})
                    </h2>
                    <ul className="mt-2 space-y-1 text-sm text-amber-900 dark:text-amber-100">
                        {props.berakhirDalam.map((p) => (
                            <li key={p.id}>
                                <span className="font-mono text-xs font-bold">{p.jenis.toUpperCase()}</span> {p.nomor} —{' '}
                                {p.dokter ?? '—'} <span className="text-xs">({p.berakhir ?? '—'})</span>
                            </li>
                        ))}
                    </ul>
                </section>
            ) : null}

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="flex items-center gap-2 font-semibold">
                    <i className="fa-solid fa-plus text-teal-600" aria-hidden="true" />
                    {s.tambah} {s.lisensi}
                </h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <Field label={s.dokter} error={form.errors.dokter_id}>
                        <select
                            value={form.data.dokter_id}
                            onChange={(e) => form.setData('dokter_id', e.target.value)}
                            className={inputCls}
                        >
                            <option value="">—</option>
                            {props.dokters.map((d) => (
                                <option key={d.id} value={d.id}>
                                    {d.nama} ({d.kode ?? '—'})
                                </option>
                            ))}
                        </select>
                    </Field>
                    <Field label={s.jenis} error={form.errors.jenis}>
                        <select
                            value={form.data.jenis}
                            onChange={(e) => form.setData('jenis', e.target.value)}
                            className={inputCls}
                        >
                            <option value="str">STR</option>
                            <option value="sip">SIP</option>
                            <option value="sp">SP</option>
                            <option value="sik">SIK</option>
                        </select>
                    </Field>
                    <Field label={s.nomor} error={form.errors.nomor}>
                        <input
                            value={form.data.nomor}
                            onChange={(e) => form.setData('nomor', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.penerbit} error={form.errors.penerbit}>
                        <input
                            value={form.data.penerbit}
                            onChange={(e) => form.setData('penerbit', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.mulai} error={form.errors.mulai}>
                        <input
                            type="date"
                            value={form.data.mulai}
                            onChange={(e) => form.setData('mulai', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.berakhir} error={form.errors.berakhir}>
                        <input
                            type="date"
                            value={form.data.berakhir}
                            onChange={(e) => form.setData('berakhir', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <div className="sm:col-span-2">
                        <Field label={s.catatan} error={form.errors.catatan}>
                            <input
                                value={form.data.catatan}
                                onChange={(e) => form.setData('catatan', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                </div>
                <div className="mt-5 flex justify-end">
                    <button type="button" className={btnPrimary} disabled={form.processing} onClick={kirim}>
                        {form.processing ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <h2 className="text-sm font-semibold">
                        {daftar.total} {s.lisensi}
                    </h2>
                    <select
                        aria-label={s.dokter}
                        value={dokterFilter}
                        onChange={(e) => {
                            setDokterFilter(e.target.value);
                            router.get(
                                '/sdm/lisensi',
                                e.target.value ? { dokter_id: e.target.value, page: 1 } : { page: 1 },
                                { preserveScroll: true, preserveState: true },
                            );
                        }}
                        className={`${inputCls} w-auto`}
                    >
                        <option value="">{s.semua}</option>
                        {props.dokters.map((d) => (
                            <option key={d.id} value={d.id}>
                                {d.nama}
                            </option>
                        ))}
                    </select>
                </div>
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.dokter}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jenis}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nomor}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.mulai}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.berakhir}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {daftar.data.map((l) => (
                            <tr key={l.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 whitespace-nowrap">
                                    <p className="font-medium">{l.dokter ?? '—'}</p>
                                    <p className="font-mono text-xs text-stone-500">{l.dokter_kode ?? ''}</p>
                                </td>
                                <td className="px-4 py-3 text-center font-mono text-xs font-bold whitespace-nowrap">
                                    {l.jenis.toUpperCase()}
                                </td>
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{l.nomor}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{l.mulai ?? '—'}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{l.berakhir ?? '—'}</td>
                            </tr>
                        ))}
                        {daftar.data.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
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
