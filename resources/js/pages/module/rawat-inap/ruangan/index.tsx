import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ModalHapus } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface Ruangan {
    id: number;
    kode: string;
    nama: string;
    jenis_ruang: string;
    kelas: number | null;
    aktif: boolean;
    jumlah_kamar: number;
    jumlah_kasur: number;
}

interface Props {
    ruangans: Ruangan[];
}

export default function RuanganPage({ ruangans }: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [formTerbuka, setFormTerbuka] = useState(false);
    const [editId, setEditId] = useState<number | null>(null);
    const [hapusId, setHapusId] = useState<number | null>(null);

    const form = useForm<{
        kode: string;
        nama: string;
        jenis_ruang: string;
        kelas: string;
        aktif: boolean;
    }>({ kode: '', nama: '', jenis_ruang: '', kelas: '', aktif: true });

    const bukaTambah = () => {
        setEditId(null);
        form.reset();
        form.setData({ kode: '', nama: '', jenis_ruang: '', kelas: '', aktif: true });
        setFormTerbuka(true);
    };

    const bukaUbah = (r: Ruangan) => {
        setEditId(r.id);
        form.clearErrors();
        form.setData({
            kode: r.kode,
            nama: r.nama,
            jenis_ruang: r.jenis_ruang,
            kelas: r.kelas === null ? '' : String(r.kelas),
            aktif: r.aktif,
        });
        setFormTerbuka(true);
    };

    const kirim = () => {
        form.transform((data) => ({
            ...data,
            kelas: data.kelas === '' ? null : Number(data.kelas),
        }));
        const pilihan = { onSuccess: () => setFormTerbuka(false), preserveScroll: true };
        if (editId) {
            form.put(`/rawat-inap/ruangan/${editId}`, pilihan);
        } else {
            form.post('/rawat-inap/ruangan', pilihan);
        }
    };

    const tombolAksi =
        'inline-flex size-8 cursor-pointer items-center justify-center rounded-md border bg-white text-xs font-medium shadow-sm dark:bg-stone-800';

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.ruangan}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {ruangans.filter((r) => r.aktif).length} {s.aktif} · {ruangans.length} {s.ruangan}
                    </p>
                </div>
                <button type="button" className={btnPrimary} onClick={bukaTambah}>
                    <i className="fa-solid fa-plus" aria-hidden="true" />
                    {s.tambah}
                </button>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                Kode
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nama}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jenisRuang}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kelas}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jumlahKamar}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jumlahKasur}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.status}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {ruangans.map((r) => (
                            <tr key={r.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-mono text-xs">{r.kode}</td>
                                <td className="px-4 py-3 font-medium whitespace-nowrap">{r.nama}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{r.jenis_ruang}</td>
                                <td className="px-4 py-3 text-center">{r.kelas ?? '—'}</td>
                                <td className="px-4 py-3 text-center">{r.jumlah_kamar}</td>
                                <td className="px-4 py-3 text-center">{r.jumlah_kasur}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span
                                        className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-medium ${r.aktif ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200' : 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'}`}
                                    >
                                        <span
                                            className={`size-1.5 rounded-full ${r.aktif ? 'bg-emerald-500' : 'bg-stone-400'}`}
                                        />
                                        {r.aktif ? s.aktif : s.nonaktif}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-1.5">
                                        <button
                                            type="button"
                                            onClick={() => bukaUbah(r)}
                                            title={s.ubah}
                                            aria-label={s.ubah}
                                            className={`${tombolAksi} border-stone-300 text-stone-700 hover:bg-stone-50 dark:border-stone-700 dark:text-stone-200 dark:hover:bg-stone-700`}
                                        >
                                            <i className="fa-solid fa-pen" aria-hidden="true" />
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => setHapusId(r.id)}
                                            title={s.hapus}
                                            aria-label={s.hapus}
                                            className={`${tombolAksi} border-red-200 bg-red-50 text-red-700 hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300 dark:hover:bg-red-950/70`}
                                        >
                                            <i className="fa-solid fa-trash" aria-hidden="true" />
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {ruangans.length === 0 ? (
                            <tr>
                                <td colSpan={8} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>

            {formTerbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setFormTerbuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={editId ? s.ubah : s.tambah}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-lg flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {editId ? s.ubah : s.tambah} {s.ruangan}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setFormTerbuka(false)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="min-h-0 flex-1 space-y-4 overflow-y-auto px-5 py-4">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label="Kode">
                                    <input
                                        value={form.data.kode}
                                        onChange={(e) => form.setData('kode', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                {form.errors.kode ? <p className="text-xs text-red-600">{form.errors.kode}</p> : null}
                                <Field label={s.nama}>
                                    <input
                                        value={form.data.nama}
                                        onChange={(e) => form.setData('nama', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.jenisRuang}>
                                    <input
                                        value={form.data.jenis_ruang}
                                        onChange={(e) => form.setData('jenis_ruang', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.kelas}>
                                    <input
                                        type="number"
                                        min={0}
                                        value={form.data.kelas}
                                        onChange={(e) => form.setData('kelas', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <label className="flex cursor-pointer items-center gap-2 self-end pb-2 text-sm font-medium">
                                    <input
                                        type="checkbox"
                                        checked={form.data.aktif}
                                        onChange={(e) => form.setData('aktif', e.target.checked)}
                                        className="size-4 accent-teal-600"
                                    />
                                    {s.aktif}
                                </label>
                            </div>
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnPrimary} onClick={kirim} disabled={form.processing}>
                                {form.processing ? s.menyimpan : s.simpan}
                            </button>
                            <button type="button" className={btnSecondary} onClick={() => setFormTerbuka(false)}>
                                {s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}

            <ModalHapus
                terbuka={hapusId !== null}
                judul={s.hapus}
                keterangan={s.hapusKeterangan}
                labelBatal={s.batal}
                labelHapus={s.hapus}
                onBatal={() => setHapusId(null)}
                onYa={() => {
                    if (hapusId !== null) {
                        router.delete(`/rawat-inap/ruangan/${hapusId}`, { preserveScroll: true });
                    }
                    setHapusId(null);
                }}
            />
        </AppLayout>
    );
}
