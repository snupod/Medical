import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { GalatApi, kirimJson } from '../../../api';
import { kamus } from '../../../bahasa';
import { btnPrimary, Field, Flash, inputCls, ToastLokal } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface BarisKatalog {
    id: number;
    form: string;
    id_jenis: number;
    urut: number;
    deskripsi: string;
    kode: string | null;
    kode_hirarki: string | null;
    kode_icd: string | null;
}

interface Props {
    katalog: BarisKatalog[];
    bentuk: string;
    daftarBentuk: string[];
}

export default function Laporan(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [bentuk, setBentuk] = useState(props.bentuk);
    const [kata, setKata] = useState('');
    const formRl4 = useForm({ jenis: 'rl4a', dari: '', sampai: '' });
    const [mengirimRl4, setMengirimRl4] = useState(false);
    const [galat, setGalat] = useState('');
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    const tersaring = props.katalog.filter((k) => {
        if (!kata.trim()) return true;
        const cari = kata.trim().toLowerCase();
        return [k.deskripsi, k.kode, k.kode_icd, k.kode_hirarki]
            .filter(Boolean)
            .some((nilai) => String(nilai).toLowerCase().includes(cari));
    });

    const gantiBentuk = (nilai: string) => {
        setBentuk(nilai);
        setKata('');
        router.get('/laporan', { form: nilai }, { preserveScroll: true, preserveState: true });
    };

    const susunRl4 = async () => {
        setGalat('');
        if (!formRl4.data.dari || !formRl4.data.sampai) {
            setGalat(s.lengkapiField);
            return;
        }
        setMengirimRl4(true);
        try {
            const balasan = await kirimJson<{ message?: string }>('/integrasi/satu-sehat/antrean/rl4', {
                jenis: formRl4.data.jenis,
                dari: formRl4.data.dari,
                sampai: formRl4.data.sampai,
            });
            setToast({ pesan: balasan.message ?? s.tersimpan, kunci: Date.now() });
        } catch (e) {
            setGalat(e instanceof GalatApi ? e.message : s.galatMuat);
        } finally {
            setMengirimRl4(false);
        }
    };

    return (
        <AppLayout>
            <Flash />
            {toast ? (
                <ToastLokal
                    pesan={toast.pesan}
                    jenis="sukses"
                    kunci={toast.kunci}
                    labelTutup={s.tutup}
                    onTutup={() => setToast(null)}
                />
            ) : null}

            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                        <i className="fa-solid fa-file-medical text-teal-600" aria-hidden="true" />
                        {s.laporan}
                    </h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {props.katalog.length} {s.katalogRl}
                    </p>
                </div>
            </div>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-end gap-2">
                    {props.daftarBentuk.map((b) => (
                        <button
                            key={b}
                            type="button"
                            onClick={() => gantiBentuk(b)}
                            className={`cursor-pointer rounded-lg px-4 py-2 text-sm font-semibold transition-colors ${
                                bentuk === b
                                    ? 'bg-teal-600 text-white shadow-sm'
                                    : 'border border-stone-300 text-stone-600 hover:bg-stone-50 dark:border-stone-700 dark:text-stone-300 dark:hover:bg-stone-800'
                            }`}
                        >
                            {b}
                        </button>
                    ))}
                </div>
                <div className="relative mt-4 max-w-sm">
                    <i
                        className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-base text-stone-400"
                        aria-hidden="true"
                    />
                    <input
                        value={kata}
                        onChange={(e) => setKata(e.target.value)}
                        placeholder={s.cari}
                        aria-label={s.cari}
                        className={inputCls}
                        style={{ paddingLeft: '2.25rem' }}
                    />
                </div>
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                No
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.deskripsi}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                Kode
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                Kode Hirarki
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                ICD-10
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {tersaring.map((k) => (
                            <tr key={k.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 text-center font-mono text-xs text-stone-500">{k.urut}</td>
                                <td className="px-4 py-3">{k.deskripsi}</td>
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{k.kode ?? '—'}</td>
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">
                                    {k.kode_hirarki ?? '—'}
                                </td>
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{k.kode_icd ?? '—'}</td>
                            </tr>
                        ))}
                        {tersaring.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="flex items-center gap-2 font-semibold">
                    <i className="fa-solid fa-paper-plane text-teal-600" aria-hidden="true" />
                    {s.susunRl4Kemkes}
                </h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <Field label={s.jenis}>
                        <select
                            value={formRl4.data.jenis}
                            onChange={(e) => formRl4.setData('jenis', e.target.value)}
                            className={inputCls}
                        >
                            <option value="rl4a">RL 4A — {s.operasi}</option>
                            <option value="rl4b">RL 4B — {s.kelahiran}</option>
                        </select>
                    </Field>
                    <Field label={s.dari}>
                        <input
                            type="date"
                            value={formRl4.data.dari}
                            onChange={(e) => formRl4.setData('dari', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.sampai}>
                        <input
                            type="date"
                            value={formRl4.data.sampai}
                            onChange={(e) => formRl4.setData('sampai', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <div className="flex items-end">
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={mengirimRl4}
                            onClick={() => void susunRl4()}
                        >
                            {mengirimRl4 ? s.menyimpan : s.susunLaporan}
                        </button>
                    </div>
                </div>
                {galat ? (
                    <p className="mt-4 flex items-center gap-2 rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
                        <i className="fa-solid fa-triangle-exclamation" aria-hidden="true" />
                        {galat}
                    </p>
                ) : null}
                <p className="mt-3 text-xs text-stone-500">
                    <i className="fa-solid fa-circle-info mr-1.5" aria-hidden="true" />
                    {s.susunRl4Petunjuk}
                </p>
            </section>
        </AppLayout>
    );
}
