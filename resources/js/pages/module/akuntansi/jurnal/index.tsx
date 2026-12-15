import { router, useForm, usePage } from '@inertiajs/react';
import { Fragment, useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface BarisDetail {
    coa_id: number;
    kode_coa: string | null;
    nama_coa: string | null;
    debit: number;
    kredit: number;
}

interface BarisJurnal {
    id: number;
    nomor: string;
    tanggal: string;
    keterangan: string | null;
    total_debit: number;
    total_kredit: number;
    diposting: boolean;
    details: BarisDetail[];
}

interface CoaPilihan {
    id: number;
    kode: string;
    nama: string;
}

interface Props {
    daftar: Paged<BarisJurnal>;
    coas: CoaPilihan[];
}

interface DetailForm {
    coa_id: string;
    debit: string;
    kredit: string;
}

export default function Jurnal(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const daftar = props.daftar;

    const form = useForm({ nomor: '', tanggal: '', keterangan: '' });
    const [details, setDetails] = useState<DetailForm[]>([
        { coa_id: '', debit: '', kredit: '' },
        { coa_id: '', debit: '', kredit: '' },
    ]);
    const [terbukaId, setTerbukaId] = useState<number | null>(null);

    const totalDebit = details.reduce((acc, d) => acc + (Number(d.debit) || 0), 0);
    const totalKredit = details.reduce((acc, d) => acc + (Number(d.kredit) || 0), 0);
    const seimbang = totalDebit === totalKredit && totalDebit > 0;

    const ubahDetail = (i: number, kunci: keyof DetailForm, v: string) =>
        setDetails((lama) => lama.map((d, j) => (j === i ? { ...d, [kunci]: v } : d)));

    const kirim = () => {
        form.transform((data) => ({
            ...data,
            keterangan: data.keterangan || undefined,
            details: details
                .filter((d) => d.coa_id !== '')
                .map((d) => ({
                    coa_id: Number(d.coa_id),
                    debit: d.debit === '' ? undefined : Number(d.debit),
                    kredit: d.kredit === '' ? undefined : Number(d.kredit),
                })),
        }));
        form.post('/akuntansi/jurnal', {
            preserveScroll: true,
            onSuccess: () => {
                form.reset();
                setDetails([
                    { coa_id: '', debit: '', kredit: '' },
                    { coa_id: '', debit: '', kredit: '' },
                ]);
            },
        });
    };

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.jurnalUmum}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {daftar.total} {s.jurnalUmum}
                    </p>
                </div>
            </div>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="flex items-center gap-2 font-semibold">
                    <i className="fa-solid fa-plus text-teal-600" aria-hidden="true" />
                    {s.tambah} {s.jurnalUmum}
                </h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-3">
                    <Field label={s.nomor} error={form.errors.nomor}>
                        <input
                            value={form.data.nomor}
                            onChange={(e) => form.setData('nomor', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.tanggal} error={form.errors.tanggal}>
                        <input
                            type="date"
                            value={form.data.tanggal}
                            onChange={(e) => form.setData('tanggal', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.keterangan} error={form.errors.keterangan}>
                        <input
                            value={form.data.keterangan}
                            onChange={(e) => form.setData('keterangan', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                </div>

                <p className="mt-5 text-sm font-semibold">{s.rincianJurnal}</p>
                <div className="mt-2 space-y-2">
                    {details.map((d, i) => (
                        <div key={i} className="grid grid-cols-[2fr_1fr_1fr_auto] items-end gap-2">
                            <Field label={i === 0 ? s.coa : ''}>
                                <select
                                    value={d.coa_id}
                                    onChange={(e) => ubahDetail(i, 'coa_id', e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">—</option>
                                    {props.coas.map((c) => (
                                        <option key={c.id} value={c.id}>
                                            {c.kode} · {c.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                            <Field label={i === 0 ? s.debit : ''}>
                                <input
                                    type="number"
                                    min={0}
                                    step="any"
                                    value={d.debit}
                                    onChange={(e) => ubahDetail(i, 'debit', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={i === 0 ? s.kredit : ''}>
                                <input
                                    type="number"
                                    min={0}
                                    step="any"
                                    value={d.kredit}
                                    onChange={(e) => ubahDetail(i, 'kredit', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <button
                                type="button"
                                aria-label={s.hapus}
                                title={s.hapus}
                                disabled={details.length <= 2}
                                className="mb-0.5 inline-flex size-9 cursor-pointer items-center justify-center rounded-md border border-red-200 bg-red-50 text-red-700 transition-colors hover:bg-red-100 disabled:opacity-40 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300"
                                onClick={() => setDetails((lama) => lama.filter((_, j) => j !== i))}
                            >
                                <i className="fa-solid fa-trash" aria-hidden="true" />
                            </button>
                        </div>
                    ))}
                </div>
                <button
                    type="button"
                    className={`${btnSecondary} mt-3`}
                    onClick={() => setDetails((lama) => [...lama, { coa_id: '', debit: '', kredit: '' }])}
                >
                    <i className="fa-solid fa-plus" aria-hidden="true" />
                    {s.tambahItem}
                </button>

                <div className="mt-4 flex flex-wrap items-center justify-between gap-2 rounded-lg bg-stone-50 px-4 py-3 dark:bg-stone-800">
                    <p className="text-sm">
                        {s.totalDebit}: <span className="font-mono font-bold">{totalDebit.toLocaleString()}</span>
                        {' · '}
                        {s.totalKredit}: <span className="font-mono font-bold">{totalKredit.toLocaleString()}</span>
                    </p>
                    <p className={`text-xs font-semibold ${seimbang ? 'text-emerald-600' : 'text-amber-600'}`}>
                        <i
                            className={`fa-solid ${seimbang ? 'fa-circle-check' : 'fa-scale-balanced'} mr-1`}
                            aria-hidden="true"
                        />
                        {seimbang ? s.seimbang : s.belumSeimbang}
                    </p>
                </div>

                <div className="mt-5 flex justify-end">
                    <button
                        type="button"
                        className={btnPrimary}
                        disabled={form.processing || !seimbang}
                        onClick={kirim}
                    >
                        {form.processing ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nomor}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tanggal}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.keterangan}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.totalDebit}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.totalKredit}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.status}
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {daftar.data.map((j) => (
                            <Fragment key={j.id}>
                                <tr
                                    key={j.id}
                                    className="cursor-pointer border-b border-stone-100 transition-colors hover:bg-stone-50 dark:border-stone-800 dark:hover:bg-stone-800/60"
                                    onClick={() => setTerbukaId(terbukaId === j.id ? null : j.id)}
                                >
                                    <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{j.nomor}</td>
                                    <td className="px-4 py-3 whitespace-nowrap">{j.tanggal}</td>
                                    <td className="px-4 py-3">{j.keterangan ?? '—'}</td>
                                    <td className="px-4 py-3 text-right font-mono text-xs whitespace-nowrap">
                                        {j.total_debit.toLocaleString()}
                                    </td>
                                    <td className="px-4 py-3 text-right font-mono text-xs whitespace-nowrap">
                                        {j.total_kredit.toLocaleString()}
                                    </td>
                                    <td className="px-4 py-3 text-center whitespace-nowrap">
                                        <span
                                            className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-medium ${j.diposting ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200' : 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200'}`}
                                        >
                                            <i
                                                className={`fa-solid fa-chevron-${terbukaId === j.id ? 'up' : 'down'} text-[10px]`}
                                                aria-hidden="true"
                                            />
                                            {j.diposting ? s.diposting : s.draf}
                                        </span>
                                    </td>
                                </tr>
                                {terbukaId === j.id ? (
                                    <tr
                                        key={`${j.id}-detail`}
                                        className="border-b border-stone-100 bg-stone-50 dark:border-stone-800 dark:bg-stone-800/50"
                                    >
                                        <td colSpan={6} className="px-4 py-3">
                                            <ul className="space-y-1 text-xs">
                                                {j.details.map((d, i) => (
                                                    <li key={i} className="flex flex-wrap justify-between gap-2">
                                                        <span>
                                                            {d.kode_coa} · {d.nama_coa}
                                                        </span>
                                                        <span className="font-mono">
                                                            D {d.debit.toLocaleString()} · K {d.kredit.toLocaleString()}
                                                        </span>
                                                    </li>
                                                ))}
                                            </ul>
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
                    <NomorHalaman
                        aktif={daftar.current_page}
                        total={daftar.last_page}
                        onPilih={(halaman) =>
                            router.get(
                                '/akuntansi/jurnal',
                                { page: halaman },
                                { preserveScroll: true, preserveState: true },
                            )
                        }
                    />
                </div>
            </section>
        </AppLayout>
    );
}
