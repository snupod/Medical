import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface PoliPilihan {
    id: number;
    nama: string;
    kode: string;
    jenis: string;
}

interface DokterPilihan {
    id: number;
    nama: string;
}

interface LoketMonitor {
    id: number;
    nama: string;
    kategori: string;
    dokter_id: number | null;
    dokter_nama?: string;
    is_active: boolean;
    urutan: number;
    polis: number[];
    poli: { id: number; nama: string } | null;
}

interface Props {
    lokets: LoketMonitor[];
    polis: PoliPilihan[];
    dokters: DokterPilihan[];
}

const WARNA_KATEGORI: Record<string, string> = {
    pendaftaran: 'bg-blue-50 text-blue-700 dark:bg-blue-900/40 dark:text-blue-200',
    perawat: 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200',
    dokter: 'bg-teal-50 text-teal-700 dark:bg-teal-900/40 dark:text-teal-200',
};

export default function Loket({ lokets, polis, dokters }: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [formTerbuka, setFormTerbuka] = useState(false);
    const [editId, setEditId] = useState<number | null>(null);

    const form = useForm<{
        nama: string;
        kategori: string;
        poli_ids: number[];
        dokter_id: string;
        urutan: number;
        is_active: boolean;
    }>({
        nama: '',
        kategori: 'pendaftaran',
        poli_ids: [],
        dokter_id: '',
        urutan: 1,
        is_active: true,
    });

    const labelKategori = (kategori: string) =>
        kategori === 'perawat' ? s.perawat : kategori === 'dokter' ? s.dokter : s.pendaftaran;

    const namaPoli = (loket: LoketMonitor) => {
        const nama = loket.polis
            .map((id) => polis.find((p) => p.id === id)?.nama)
            .filter(Boolean)
            .join(', ');
        return nama || loket.poli?.nama || '—';
    };

    const bukaTambah = () => {
        setEditId(null);
        form.reset();
        form.setData({
            nama: '',
            kategori: 'pendaftaran',
            poli_ids: [],
            dokter_id: '',
            urutan: lokets.length + 1,
            is_active: true,
        });
        setFormTerbuka(true);
    };

    const bukaUbah = (loket: LoketMonitor) => {
        setEditId(loket.id);
        form.clearErrors();
        form.setData({
            nama: loket.nama,
            kategori: loket.kategori,
            poli_ids: [...loket.polis],
            dokter_id: loket.dokter_id ? String(loket.dokter_id) : '',
            urutan: loket.urutan,
            is_active: loket.is_active,
        });
        setFormTerbuka(true);
    };

    const kirim = () => {
        form.transform((data) => ({
            ...data,
            dokter_id: data.dokter_id ? Number(data.dokter_id) : null,
            urutan: Number(data.urutan),
        }));
        const pilihan = { onSuccess: () => setFormTerbuka(false), preserveScroll: true };
        if (editId) {
            form.put(`/loket/${editId}`, pilihan);
        } else {
            form.post('/loket', pilihan);
        }
    };

    const toggleAktif = (loket: LoketMonitor) => {
        router.put(
            `/loket/${loket.id}`,
            {
                nama: loket.nama,
                kategori: loket.kategori,
                poli_ids: loket.polis,
                dokter_id: loket.dokter_id,
                urutan: loket.urutan,
                is_active: !loket.is_active,
            },
            { preserveScroll: true },
        );
    };

    const tombolAksi =
        'inline-flex cursor-pointer items-center justify-center rounded-md border bg-white px-2.5 py-1.5 text-xs font-medium shadow-sm dark:bg-stone-800';

    return (
        <AppLayout>
            <Flash />

            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.loketMonitor}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {lokets.filter((l) => l.is_active).length} {s.aktif} · {lokets.length} {s.loketMonitor}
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
                                {s.nama}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kategori}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.poli}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.dokter}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.urutan}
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
                        {lokets.map((loket) => (
                            <tr
                                key={loket.id}
                                className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-4 py-3 font-medium whitespace-nowrap">{loket.nama}</td>
                                <td className="px-4 py-3 whitespace-nowrap">
                                    <span
                                        className={`inline-flex items-center rounded-full px-2.5 py-1 text-xs font-medium ${WARNA_KATEGORI[loket.kategori] ?? 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'}`}
                                    >
                                        {labelKategori(loket.kategori)}
                                    </span>
                                </td>
                                <td className="px-4 py-3">{namaPoli(loket)}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{loket.dokter_nama ?? '—'}</td>
                                <td className="px-4 py-3 text-center">{loket.urutan}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span
                                        className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-medium ${
                                            loket.is_active
                                                ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
                                                : 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'
                                        }`}
                                    >
                                        <span
                                            className={`size-1.5 rounded-full ${
                                                loket.is_active ? 'bg-emerald-500' : 'bg-stone-400'
                                            }`}
                                        />
                                        {loket.is_active ? s.aktif : s.nonaktif}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-1.5">
                                        <button
                                            type="button"
                                            onClick={() => bukaUbah(loket)}
                                            title={s.ubah}
                                            aria-label={s.ubah}
                                            className={`${tombolAksi} border-stone-300 text-stone-700 hover:bg-stone-50 dark:border-stone-700 dark:text-stone-200 dark:hover:bg-stone-700`}
                                        >
                                            <i className="fa-solid fa-pen" aria-hidden="true" />
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => toggleAktif(loket)}
                                            title={loket.is_active ? s.nonaktifkan : s.aktifkan}
                                            aria-label={loket.is_active ? s.nonaktifkan : s.aktifkan}
                                            className={
                                                loket.is_active
                                                    ? `${tombolAksi} border-red-200 bg-red-50 text-red-700 hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300 dark:hover:bg-red-950/70`
                                                    : `${tombolAksi} border-emerald-200 bg-emerald-50 text-emerald-700 hover:bg-emerald-100 dark:border-emerald-900/60 dark:bg-emerald-950/40 dark:text-emerald-300 dark:hover:bg-emerald-950/70`
                                            }
                                        >
                                            <i className="fa-solid fa-power-off" aria-hidden="true" />
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {lokets.length === 0 ? (
                            <tr>
                                <td colSpan={7} className="px-4 py-10 text-center text-stone-500">
                                    <i
                                        className="fa-solid fa-display mb-3 block text-4xl text-stone-300 dark:text-stone-600"
                                        aria-hidden="true"
                                    />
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
                                {editId ? s.ubah : s.tambah} {s.loketMonitor}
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
                                    <Field label={s.nama}>
                                        <input
                                            value={form.data.nama}
                                            onChange={(e) => form.setData('nama', e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    {form.errors.nama ? (
                                        <p className="mt-1 text-xs text-red-600">{form.errors.nama}</p>
                                    ) : null}
                                </div>
                                <Field label={s.kategori}>
                                    <select
                                        value={form.data.kategori}
                                        onChange={(e) => form.setData('kategori', e.target.value)}
                                        className={inputCls}
                                    >
                                        <option value="pendaftaran">{s.pendaftaran}</option>
                                        <option value="perawat">{s.perawat}</option>
                                        <option value="dokter">{s.dokter}</option>
                                    </select>
                                </Field>
                                <Field label={s.dokter}>
                                    <select
                                        value={form.data.dokter_id}
                                        onChange={(e) => form.setData('dokter_id', e.target.value)}
                                        className={inputCls}
                                    >
                                        <option value="">—</option>
                                        {dokters.map((d) => (
                                            <option key={d.id} value={d.id}>
                                                {d.nama}
                                            </option>
                                        ))}
                                    </select>
                                </Field>
                                <Field label={s.urutan}>
                                    <input
                                        type="number"
                                        min={0}
                                        value={form.data.urutan}
                                        onChange={(e) => form.setData('urutan', Number(e.target.value))}
                                        className={inputCls}
                                    />
                                </Field>
                                <label className="flex cursor-pointer items-center gap-2 self-end pb-2 text-sm font-medium">
                                    <input
                                        type="checkbox"
                                        checked={form.data.is_active}
                                        onChange={(e) => form.setData('is_active', e.target.checked)}
                                        className="size-4 accent-teal-600"
                                    />
                                    {s.aktif}
                                </label>
                            </div>

                            <Field label={s.poli}>
                                <div className="max-h-44 space-y-1 overflow-y-auto rounded-md border border-stone-300 px-3 py-2 dark:border-stone-700">
                                    {polis.map((p) => (
                                        <label
                                            key={p.id}
                                            className="flex cursor-pointer items-center gap-2 py-0.5 text-sm"
                                        >
                                            <input
                                                type="checkbox"
                                                checked={form.data.poli_ids.includes(p.id)}
                                                onChange={(e) =>
                                                    form.setData(
                                                        'poli_ids',
                                                        e.target.checked
                                                            ? [...form.data.poli_ids, p.id]
                                                            : form.data.poli_ids.filter((id) => id !== p.id),
                                                    )
                                                }
                                                className="size-4 accent-teal-600"
                                            />
                                            {p.nama}
                                        </label>
                                    ))}
                                    {polis.length === 0 ? <p className="text-sm text-stone-500">{s.kosong}</p> : null}
                                </div>
                            </Field>
                            {form.errors.poli_ids ? (
                                <p className="text-xs text-red-600">{form.errors.poli_ids}</p>
                            ) : null}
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
        </AppLayout>
    );
}
