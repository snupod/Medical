import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface IndikatorNilai {
    id: number;
    kode: string;
    nilai: boolean;
    berlaku: boolean;
}

interface Keluarga {
    id: number;
    no_kk: string;
    alamat: string | null;
    jml_anggota: number | null;
    iks: number;
    kategori: string;
    indikators: IndikatorNilai[];
}

interface Props {
    daftar: Keluarga[];
    kodeIndikator: string[];
}

export default function Pispk(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const formKeluarga = useForm({ no_kk: '', alamat: '', jml_anggota: '' });
    const [keluargaId, setKeluargaId] = useState('');
    const [kode, setKode] = useState(props.kodeIndikator[0] ?? '');
    const [nilai, setNilai] = useState(true);
    const [berlaku, setBerlaku] = useState(true);
    const formIndikator = useForm({ keluarga_id: '', kode: '', nilai: true, berlaku: true });

    const kirimKeluarga = () => {
        formKeluarga.transform((d) => ({
            ...d,
            alamat: d.alamat || undefined,
            jml_anggota: d.jml_anggota === '' ? undefined : Number(d.jml_anggota),
        }));
        formKeluarga.post('/prog/pispk', { preserveScroll: true, onSuccess: () => formKeluarga.reset() });
    };

    const kirimIndikator = () => {
        formIndikator.setData({ keluarga_id: keluargaId, kode, nilai, berlaku });
        formIndikator.post('/prog/pispk/indikator', { preserveScroll: true });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.pispk}</h1>

            <div className="mt-4 grid items-start gap-4 lg:grid-cols-2">
                <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="flex items-center gap-2 font-semibold">
                        <i className="fa-solid fa-house-user text-teal-600" aria-hidden="true" />
                        {s.keluargaBaru}
                    </h2>
                    <div className="mt-4 grid gap-4">
                        <Field label={s.noKk} error={formKeluarga.errors.no_kk}>
                            <input
                                value={formKeluarga.data.no_kk}
                                onChange={(e) => formKeluarga.setData('no_kk', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.alamat} error={formKeluarga.errors.alamat}>
                            <input
                                value={formKeluarga.data.alamat}
                                onChange={(e) => formKeluarga.setData('alamat', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.jumlahAnggota} error={formKeluarga.errors.jml_anggota}>
                            <input
                                type="number"
                                min={0}
                                value={formKeluarga.data.jml_anggota}
                                onChange={(e) => formKeluarga.setData('jml_anggota', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                    <div className="mt-5 flex justify-end">
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={formKeluarga.processing}
                            onClick={kirimKeluarga}
                        >
                            {formKeluarga.processing ? s.menyimpan : s.simpan}
                        </button>
                    </div>
                </section>

                <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="flex items-center gap-2 font-semibold">
                        <i className="fa-solid fa-list-check text-teal-600" aria-hidden="true" />
                        {s.nilaiIndikator}
                    </h2>
                    <div className="mt-4 grid gap-4 sm:grid-cols-2">
                        <Field label="KK">
                            <select
                                value={keluargaId}
                                onChange={(e) => setKeluargaId(e.target.value)}
                                className={inputCls}
                            >
                                <option value="">—</option>
                                {props.daftar.map((k) => (
                                    <option key={k.id} value={k.id}>
                                        {k.no_kk}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.indikator}>
                            <select value={kode} onChange={(e) => setKode(e.target.value)} className={inputCls}>
                                {props.kodeIndikator.map((k) => (
                                    <option key={k} value={k}>
                                        {k}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <label className="flex cursor-pointer items-center gap-2 text-sm font-medium">
                            <input
                                type="checkbox"
                                checked={nilai}
                                onChange={(e) => setNilai(e.target.checked)}
                                className="size-4 accent-teal-600"
                            />
                            {s.nilai}
                        </label>
                        <label className="flex cursor-pointer items-center gap-2 text-sm font-medium">
                            <input
                                type="checkbox"
                                checked={berlaku}
                                onChange={(e) => setBerlaku(e.target.checked)}
                                className="size-4 accent-teal-600"
                            />
                            {s.berlaku}
                        </label>
                    </div>
                    <div className="mt-5 flex justify-end">
                        <button
                            type="button"
                            className={btnSecondary}
                            disabled={formIndikator.processing || !keluargaId || !kode}
                            onClick={kirimIndikator}
                        >
                            {formIndikator.processing ? s.menyimpan : s.simpan}
                        </button>
                    </div>
                </section>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.noKk}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.alamat}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jumlahAnggota}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                IKS
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kategori}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.daftar.map((k) => (
                            <tr key={k.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{k.no_kk}</td>
                                <td className="px-4 py-3">{k.alamat ?? '—'}</td>
                                <td className="px-4 py-3 text-center">{k.jml_anggota ?? '—'}</td>
                                <td className="px-4 py-3 text-center font-bold text-teal-700 dark:text-teal-300">
                                    {k.iks.toLocaleString()}%
                                </td>
                                <td className="px-4 py-3 whitespace-nowrap">{k.kategori}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <button
                                        type="button"
                                        className={btnSecondary}
                                        onClick={() =>
                                            router.post(
                                                '/prog/pispk/hitung',
                                                { keluarga_id: k.id },
                                                { preserveScroll: true },
                                            )
                                        }
                                    >
                                        <i className="fa-solid fa-calculator" aria-hidden="true" />
                                        {s.hitungIks}
                                    </button>
                                </td>
                            </tr>
                        ))}
                        {props.daftar.length === 0 ? (
                            <tr>
                                <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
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
