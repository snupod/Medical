import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface Penyakit {
    id: number;
    kode: string;
    nama: string;
    kategori: string;
    klb_ambang: number | null;
}

interface Laporan {
    id: number;
    penyakit_id: number;
    nama_penyakit?: string | null;
    tahun: number;
    minggu_ke: number;
    suspek: number | null;
    konfirmasi: number | null;
    [kunci: string]: unknown;
}

interface Props {
    penyakits: Penyakit[];
    laporan: Laporan[];
    alerts: Record<string, unknown>[];
    filter: { tahun: number; minggu: number };
}

export default function Surveilans(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [tahun, setTahun] = useState(String(props.filter.tahun));
    const [minggu, setMinggu] = useState(String(props.filter.minggu));

    const formPenyakit = useForm({ kode: '', nama: '', kategori: '', klb_ambang: '' });
    const formLapor = useForm({
        penyakit_id: '',
        tahun: String(props.filter.tahun),
        minggu_ke: String(props.filter.minggu),
        suspek: '',
        konfirmasi: '',
    });

    const kirimPenyakit = () => {
        formPenyakit.transform((d) => ({
            ...d,
            klb_ambang: d.klb_ambang === '' ? undefined : Number(d.klb_ambang),
        }));
        formPenyakit.post('/prog/surveilans/penyakit', { preserveScroll: true, onSuccess: () => formPenyakit.reset() });
    };

    const kirimLapor = () => {
        formLapor.transform((d) => ({
            ...d,
            penyakit_id: Number(d.penyakit_id),
            tahun: Number(d.tahun),
            minggu_ke: Number(d.minggu_ke),
            suspek: d.suspek === '' ? undefined : Number(d.suspek),
            konfirmasi: d.konfirmasi === '' ? undefined : Number(d.konfirmasi),
        }));
        formLapor.post('/prog/surveilans/lapor', { preserveScroll: true, onSuccess: () => formLapor.reset() });
    };

    const terapkanFilter = () => {
        router.get(
            '/prog/surveilans',
            { tahun: Number(tahun), minggu: Number(minggu) },
            { preserveScroll: true, preserveState: true },
        );
    };

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                    <i className="fa-solid fa-triangle-exclamation text-teal-600" aria-hidden="true" />
                    {s.surveilans}
                </h1>
                <div className="flex items-end gap-2">
                    <Field label={s.tahun}>
                        <input
                            type="number"
                            value={tahun}
                            onChange={(e) => setTahun(e.target.value)}
                            className={`${inputCls} w-24`}
                        />
                    </Field>
                    <Field label={s.mingguKe}>
                        <input
                            type="number"
                            min={1}
                            max={53}
                            value={minggu}
                            onChange={(e) => setMinggu(e.target.value)}
                            className={`${inputCls} w-20`}
                        />
                    </Field>
                    <button type="button" className={btnSecondary} onClick={terapkanFilter}>
                        <i className="fa-solid fa-filter" aria-hidden="true" />
                        {s.filter}
                    </button>
                </div>
            </div>

            {props.alerts.length > 0 ? (
                <section className="mt-4 rounded-lg border border-amber-200 bg-amber-50 p-4 dark:border-amber-900 dark:bg-amber-950/30">
                    <h2 className="flex items-center gap-2 text-sm font-semibold text-amber-800 dark:text-amber-200">
                        <i className="fa-solid fa-bell" aria-hidden="true" />
                        Alert ({props.alerts.length})
                    </h2>
                    <ul className="mt-2 space-y-1 font-mono text-xs text-amber-900 dark:text-amber-100">
                        {props.alerts.map((a, i) => (
                            <li key={i}>{JSON.stringify(a)}</li>
                        ))}
                    </ul>
                </section>
            ) : null}

            <div className="mt-4 grid items-start gap-4 lg:grid-cols-2">
                <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="font-semibold">{s.tambahPenyakit}</h2>
                    <div className="mt-4 grid gap-4 sm:grid-cols-2">
                        <Field label="Kode" error={formPenyakit.errors.kode}>
                            <input
                                value={formPenyakit.data.kode}
                                onChange={(e) => formPenyakit.setData('kode', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.nama} error={formPenyakit.errors.nama}>
                            <input
                                value={formPenyakit.data.nama}
                                onChange={(e) => formPenyakit.setData('nama', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.kategori} error={formPenyakit.errors.kategori}>
                            <input
                                value={formPenyakit.data.kategori}
                                onChange={(e) => formPenyakit.setData('kategori', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label="KLB Ambang" error={formPenyakit.errors.klb_ambang}>
                            <input
                                type="number"
                                min={0}
                                value={formPenyakit.data.klb_ambang}
                                onChange={(e) => formPenyakit.setData('klb_ambang', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                    <div className="mt-5 flex justify-end">
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={formPenyakit.processing}
                            onClick={kirimPenyakit}
                        >
                            {formPenyakit.processing ? s.menyimpan : s.simpan}
                        </button>
                    </div>
                </section>

                <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="font-semibold">{s.laporMingguan}</h2>
                    <div className="mt-4 grid gap-4 sm:grid-cols-2">
                        <div className="sm:col-span-2">
                            <Field label={s.penyakit} error={formLapor.errors.penyakit_id}>
                                <select
                                    value={formLapor.data.penyakit_id}
                                    onChange={(e) => formLapor.setData('penyakit_id', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">—</option>
                                    {props.penyakits.map((p) => (
                                        <option key={p.id} value={p.id}>
                                            {p.kode} · {p.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                        </div>
                        <Field label={s.tahun} error={formLapor.errors.tahun}>
                            <input
                                type="number"
                                value={formLapor.data.tahun}
                                onChange={(e) => formLapor.setData('tahun', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.mingguKe} error={formLapor.errors.minggu_ke}>
                            <input
                                type="number"
                                min={1}
                                max={53}
                                value={formLapor.data.minggu_ke}
                                onChange={(e) => formLapor.setData('minggu_ke', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.suspek} error={formLapor.errors.suspek}>
                            <input
                                type="number"
                                min={0}
                                value={formLapor.data.suspek}
                                onChange={(e) => formLapor.setData('suspek', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.konfirmasiKasus} error={formLapor.errors.konfirmasi}>
                            <input
                                type="number"
                                min={0}
                                value={formLapor.data.konfirmasi}
                                onChange={(e) => formLapor.setData('konfirmasi', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                    <div className="mt-5 flex justify-end">
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={formLapor.processing}
                            onClick={kirimLapor}
                        >
                            {formLapor.processing ? s.menyimpan : s.simpan}
                        </button>
                    </div>
                </section>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.penyakit}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tahun}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.mingguKe}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.suspek}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.konfirmasiKasus}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.laporan.map((l) => (
                            <tr key={l.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 whitespace-nowrap">
                                    {l.nama_penyakit ??
                                        props.penyakits.find((p) => p.id === l.penyakit_id)?.nama ??
                                        l.penyakit_id}
                                </td>
                                <td className="px-4 py-3 text-center">{l.tahun}</td>
                                <td className="px-4 py-3 text-center">{l.minggu_ke}</td>
                                <td className="px-4 py-3 text-center">{l.suspek ?? '—'}</td>
                                <td className="px-4 py-3 text-center">{l.konfirmasi ?? '—'}</td>
                            </tr>
                        ))}
                        {props.laporan.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>
        </AppLayout>
    );
}
