import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface Aset {
    id: number;
    nomor: string;
    nama: string;
    kategori: string;
    harga_beli: number;
    umur_tahun: number | null;
    tanggal_terima: string | null;
    lokasi: string | null;
    kondisi: string | null;
}

interface Pindah {
    id: number;
    aset_id?: number | null;
    lokasi_baru?: string | null;
    tanggal?: string | null;
    [kunci: string]: unknown;
}

interface OpnameAset {
    id: number;
    aset_id?: number | null;
    kondisi?: string | null;
    petugas?: string | null;
    catatan?: string | null;
    [kunci: string]: unknown;
}

interface Petugas {
    id: number;
    nama: string;
}

interface Props {
    daftar: Paged<Aset>;
    asetsPindah: Pindah[];
    opnames: OpnameAset[];
    petugas: Petugas[];
}

export default function AsetPage(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const locale = tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';
    const daftar = props.daftar;

    const [pindahId, setPindahId] = useState<number | null>(null);
    const [lokasiBaru, setLokasiBaru] = useState('');
    const [tanggalPindah, setTanggalPindah] = useState('');

    const form = useForm({
        nomor: '',
        nama: '',
        kategori: '',
        harga_beli: '',
        umur_tahun: '',
        tanggal_terima: '',
        lokasi: '',
        kondisi: '',
    });

    const kirim = () => {
        form.transform((d) => ({
            ...d,
            harga_beli: d.harga_beli === '' ? undefined : Number(d.harga_beli),
            umur_tahun: d.umur_tahun === '' ? undefined : Number(d.umur_tahun),
            tanggal_terima: d.tanggal_terima || undefined,
            lokasi: d.lokasi || undefined,
            kondisi: d.kondisi || undefined,
        }));
        form.post('/aset', {
            preserveScroll: true,
            onSuccess: () => form.reset(),
        });
    };

    const kirimPindah = () => {
        if (pindahId === null) return;
        router.post(
            `/aset/${pindahId}/pindah`,
            { lokasi_baru: lokasiBaru, tanggal: tanggalPindah || undefined },
            { preserveScroll: true, onSuccess: () => setPindahId(null) },
        );
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.aset}</h1>
            <p className="mt-1 text-sm text-stone-500">
                {daftar.total} {s.aset}
            </p>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="flex items-center gap-2 font-semibold">
                    <i className="fa-solid fa-plus text-teal-600" aria-hidden="true" />
                    {s.tambah} {s.aset}
                </h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <Field label={s.nomorAset} error={form.errors.nomor}>
                        <input
                            value={form.data.nomor}
                            onChange={(e) => form.setData('nomor', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.nama} error={form.errors.nama}>
                        <input
                            value={form.data.nama}
                            onChange={(e) => form.setData('nama', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.kategori} error={form.errors.kategori}>
                        <input
                            value={form.data.kategori}
                            onChange={(e) => form.setData('kategori', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.hargaBeli} error={form.errors.harga_beli}>
                        <input
                            type="number"
                            min={0}
                            value={form.data.harga_beli}
                            onChange={(e) => form.setData('harga_beli', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.umurTahun} error={form.errors.umur_tahun}>
                        <input
                            type="number"
                            min={0}
                            value={form.data.umur_tahun}
                            onChange={(e) => form.setData('umur_tahun', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.tanggalTerima} error={form.errors.tanggal_terima}>
                        <input
                            type="date"
                            value={form.data.tanggal_terima}
                            onChange={(e) => form.setData('tanggal_terima', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.lokasi} error={form.errors.lokasi}>
                        <input
                            value={form.data.lokasi}
                            onChange={(e) => form.setData('lokasi', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.kondisi} error={form.errors.kondisi}>
                        <input
                            value={form.data.kondisi}
                            onChange={(e) => form.setData('kondisi', e.target.value)}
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
                                {s.nomorAset}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nama}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kategori}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.lokasi}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kondisi}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.hargaBeli}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {daftar.data.map((a) => (
                            <tr key={a.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{a.nomor}</td>
                                <td className="px-4 py-3 font-medium whitespace-nowrap">{a.nama}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{a.kategori}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{a.lokasi ?? '—'}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">{a.kondisi ?? '—'}</td>
                                <td className="px-4 py-3 text-right font-mono text-xs whitespace-nowrap">
                                    {Number(a.harga_beli).toLocaleString(locale)}
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-1.5">
                                        <button
                                            type="button"
                                            className={btnSecondary}
                                            onClick={() => {
                                                setPindahId(a.id);
                                                setLokasiBaru('');
                                                setTanggalPindah('');
                                            }}
                                        >
                                            <i className="fa-solid fa-right-left" aria-hidden="true" />
                                            {s.pindahAset}
                                        </button>
                                        <button
                                            type="button"
                                            className={btnSecondary}
                                            onClick={() =>
                                                router.post(`/aset/${a.id}/opname`, {}, { preserveScroll: true })
                                            }
                                        >
                                            <i className="fa-solid fa-clipboard-check" aria-hidden="true" />
                                            {s.opnameAset}
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {daftar.data.length === 0 ? (
                            <tr>
                                <td colSpan={7} className="px-4 py-10 text-center text-stone-500">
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
                            router.get('/aset', { page: halaman }, { preserveScroll: true, preserveState: true })
                        }
                    />
                </div>
            </section>

            <div className="mt-4 grid items-start gap-4 lg:grid-cols-2">
                <section className="overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                        <h2 className="text-sm font-semibold">{s.pindahAset}</h2>
                    </div>
                    <table className="w-full text-left text-sm">
                        <tbody>
                            {props.asetsPindah.map((p) => (
                                <tr
                                    key={p.id}
                                    className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                >
                                    <td className="px-4 py-2.5 font-mono text-xs">#{p.id}</td>
                                    <td className="px-4 py-2.5">{String(p.lokasi_baru ?? '—')}</td>
                                    <td className="px-4 py-2.5 whitespace-nowrap">{String(p.tanggal ?? '—')}</td>
                                </tr>
                            ))}
                            {props.asetsPindah.length === 0 ? (
                                <tr>
                                    <td className="px-4 py-8 text-center text-stone-500">{s.kosong}</td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </section>
                <section className="overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                        <h2 className="text-sm font-semibold">{s.opnameAset}</h2>
                    </div>
                    <table className="w-full text-left text-sm">
                        <tbody>
                            {props.opnames.map((o) => (
                                <tr
                                    key={o.id}
                                    className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                >
                                    <td className="px-4 py-2.5 font-mono text-xs">#{o.id}</td>
                                    <td className="px-4 py-2.5">{String(o.kondisi ?? '—')}</td>
                                    <td className="px-4 py-2.5">{String(o.petugas ?? '—')}</td>
                                    <td className="px-4 py-2.5">{String(o.catatan ?? '—')}</td>
                                </tr>
                            ))}
                            {props.opnames.length === 0 ? (
                                <tr>
                                    <td className="px-4 py-8 text-center text-stone-500">{s.kosong}</td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </section>
            </div>

            {pindahId !== null ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4"
                    onMouseDown={(e) => {
                        if (e.target === e.target) setPindahId(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.pindahAset}
                        className="w-full max-w-md overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                        onMouseDown={(e) => e.stopPropagation()}
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.pindahAset}</h2>
                            <button
                                type="button"
                                onClick={() => setPindahId(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="space-y-4 px-5 py-4">
                            <Field label={s.lokasiBaru}>
                                <input
                                    value={lokasiBaru}
                                    onChange={(e) => setLokasiBaru(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.tanggal}>
                                <input
                                    type="date"
                                    value={tanggalPindah}
                                    onChange={(e) => setTanggalPindah(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button
                                type="button"
                                className={btnPrimary}
                                disabled={!lokasiBaru.trim()}
                                onClick={kirimPindah}
                            >
                                {s.simpan}
                            </button>
                            <button type="button" className={btnSecondary} onClick={() => setPindahId(null)}>
                                {s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}
