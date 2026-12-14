import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ModalHapus } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface Kamar {
    id: number;
    nama_kamar: string;
    kelas: number;
    ruangan_id: number;
    nama_ruangan: string | null;
    jumlah_kasur: number;
}

interface OpsiRuangan {
    id: number;
    kode: string;
    nama: string;
}

interface Props {
    kamars: Kamar[];
    ruangans: OpsiRuangan[];
}

export default function KamarPage({ kamars, ruangans }: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [formTerbuka, setFormTerbuka] = useState(false);
    const [editId, setEditId] = useState<number | null>(null);
    const [hapusId, setHapusId] = useState<number | null>(null);

    const form = useForm<{
        rawat_inap_ruangan_id: string;
        nama_kamar: string;
        kelas: string;
    }>({ rawat_inap_ruangan_id: '', nama_kamar: '', kelas: '' });

    const bukaTambah = () => {
        setEditId(null);
        form.clearErrors();
        form.setData({
            rawat_inap_ruangan_id: ruangans[0] ? String(ruangans[0].id) : '',
            nama_kamar: '',
            kelas: '',
        });
        setFormTerbuka(true);
    };

    const bukaUbah = (k: Kamar) => {
        setEditId(k.id);
        form.clearErrors();
        form.setData({
            rawat_inap_ruangan_id: String(k.ruangan_id),
            nama_kamar: k.nama_kamar,
            kelas: String(k.kelas),
        });
        setFormTerbuka(true);
    };

    const kirim = () => {
        form.transform((data) => ({
            ...data,
            rawat_inap_ruangan_id: Number(data.rawat_inap_ruangan_id),
            kelas: Number(data.kelas),
        }));
        const pilihan = { onSuccess: () => setFormTerbuka(false), preserveScroll: true };
        if (editId) {
            form.put(`/rawat-inap/kamar/${editId}`, pilihan);
        } else {
            form.post('/rawat-inap/kamar', pilihan);
        }
    };

    const tombolAksi =
        'inline-flex size-8 cursor-pointer items-center justify-center rounded-md border bg-white text-xs font-medium shadow-sm dark:bg-stone-800';

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.kamar}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {kamars.length} {s.kamar}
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
                                {s.namaKamar}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.ruangan}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kelas}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jumlahKasur}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {kamars.map((k) => (
                            <tr key={k.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-medium whitespace-nowrap">{k.nama_kamar}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{k.nama_ruangan ?? '—'}</td>
                                <td className="px-4 py-3 text-center">{k.kelas}</td>
                                <td className="px-4 py-3 text-center">{k.jumlah_kasur}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-1.5">
                                        <button
                                            type="button"
                                            onClick={() => bukaUbah(k)}
                                            title={s.ubah}
                                            aria-label={s.ubah}
                                            className={`${tombolAksi} border-stone-300 text-stone-700 hover:bg-stone-50 dark:border-stone-700 dark:text-stone-200 dark:hover:bg-stone-700`}
                                        >
                                            <i className="fa-solid fa-pen" aria-hidden="true" />
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => setHapusId(k.id)}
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
                        {kamars.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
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
                                {editId ? s.ubah : s.tambah} {s.kamar}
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
                                <div className="sm:col-span-2">
                                    <Field label={s.ruangan}>
                                        <select
                                            value={form.data.rawat_inap_ruangan_id}
                                            onChange={(e) => form.setData('rawat_inap_ruangan_id', e.target.value)}
                                            className={inputCls}
                                        >
                                            <option value="">—</option>
                                            {ruangans.map((r) => (
                                                <option key={r.id} value={r.id}>
                                                    {r.kode} · {r.nama}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                    {form.errors.rawat_inap_ruangan_id ? (
                                        <p className="mt-1 text-xs text-red-600">{form.errors.rawat_inap_ruangan_id}</p>
                                    ) : null}
                                </div>
                                <Field label={s.namaKamar}>
                                    <input
                                        value={form.data.nama_kamar}
                                        onChange={(e) => form.setData('nama_kamar', e.target.value)}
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
                        router.delete(`/rawat-inap/kamar/${hapusId}`, { preserveScroll: true });
                    }
                    setHapusId(null);
                }}
            />
        </AppLayout>
    );
}
