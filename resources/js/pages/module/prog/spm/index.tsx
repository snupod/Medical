import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface BarisSpm {
    id: number;
    indikator: string;
    target: number;
    capaian: number;
    periode: string;
    persen: number;
}

interface RingkasSpm {
    indikator: string;
    target: number;
    capaian: number;
    persen: number;
}

interface Props {
    daftar: BarisSpm[];
    ringkasan: RingkasSpm[];
    periode: string;
}

export default function Spm(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [periodeFilter, setPeriodeFilter] = useState(props.periode);
    const form = useForm({ indikator: '', target: '', capaian: '', periode: props.periode });

    const kirim = () => {
        form.transform((d) => ({
            ...d,
            target: Number(d.target),
            capaian: Number(d.capaian),
        }));
        form.post('/prog/spm', { preserveScroll: true, onSuccess: () => form.reset() });
    };

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <h1 className="mt-2 text-2xl font-bold">{s.capaianSpm}</h1>
                <div className="flex items-end gap-2">
                    <Field label={s.periode}>
                        <input
                            value={periodeFilter}
                            onChange={(e) => setPeriodeFilter(e.target.value)}
                            placeholder="YYYY-MM"
                            className={`${inputCls} w-32`}
                        />
                    </Field>
                    <button
                        type="button"
                        className={btnSecondary}
                        onClick={() =>
                            router.get('/prog/spm', periodeFilter ? { periode: periodeFilter } : {}, {
                                preserveScroll: true,
                                preserveState: true,
                            })
                        }
                    >
                        <i className="fa-solid fa-filter" aria-hidden="true" />
                        {s.filter}
                    </button>
                </div>
            </div>

            {props.ringkasan.length > 0 ? (
                <div className="mt-4 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                    {props.ringkasan.map((r) => (
                        <div
                            key={r.indikator}
                            className="rounded-lg border border-stone-200 bg-white p-4 shadow-sm dark:border-stone-800 dark:bg-stone-900"
                        >
                            <p className="truncate text-sm font-medium">{r.indikator}</p>
                            <p className="mt-1 font-mono text-2xl font-bold text-teal-700 dark:text-teal-300">
                                {r.persen.toLocaleString()}%
                            </p>
                            <div className="mt-2 h-2 overflow-hidden rounded-full bg-stone-100 dark:bg-stone-800">
                                <div
                                    className="h-full rounded-full bg-gradient-to-r from-teal-600 to-cyan-500"
                                    style={{ width: `${Math.min(100, Math.max(0, r.persen))}%` }}
                                />
                            </div>
                            <p className="mt-1 text-xs text-stone-500">
                                {s.capaian} {r.capaian} / {s.target} {r.target}
                            </p>
                        </div>
                    ))}
                </div>
            ) : null}

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="font-semibold">{s.susunLaporan}</h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <Field label={s.indikator} error={form.errors.indikator}>
                        <input
                            value={form.data.indikator}
                            onChange={(e) => form.setData('indikator', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.target} error={form.errors.target}>
                        <input
                            type="number"
                            min={0}
                            step="any"
                            value={form.data.target}
                            onChange={(e) => form.setData('target', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.capaian} error={form.errors.capaian}>
                        <input
                            type="number"
                            min={0}
                            step="any"
                            value={form.data.capaian}
                            onChange={(e) => form.setData('capaian', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.periode} error={form.errors.periode}>
                        <input
                            value={form.data.periode}
                            onChange={(e) => form.setData('periode', e.target.value)}
                            placeholder="YYYY-MM"
                            className={inputCls}
                        />
                    </Field>
                </div>
                <div className="mt-5 flex justify-end">
                    <button type="button" className={btnPrimary} disabled={form.processing} onClick={kirim}>
                        {form.processing ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.indikator}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.target}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.capaian}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                %
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.periode}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.daftar.map((d) => (
                            <tr key={d.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 whitespace-nowrap">{d.indikator}</td>
                                <td className="px-4 py-3 text-right">{d.target}</td>
                                <td className="px-4 py-3 text-right">{d.capaian}</td>
                                <td className="px-4 py-3 text-right font-medium text-teal-700 dark:text-teal-300">
                                    {d.persen.toLocaleString()}%
                                </td>
                                <td className="px-4 py-3 whitespace-nowrap">{d.periode}</td>
                            </tr>
                        ))}
                        {props.daftar.length === 0 ? (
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
