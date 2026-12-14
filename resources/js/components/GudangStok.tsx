import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { GalatApi, kirimJson } from '../api';
import { kamus } from '../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ToastLokal } from './Controls';
import AppLayout from '../layouts/AppLayout';
import type { SharedProps } from '../types';

export interface RingkasStok {
    kode: string;
    nama: string;
    total_stok: number;
}

/** Halaman stok gudang generik: ringkasan per barang + modal penyesuaian. */
export function HalamanStokGudang({
    judul,
    ringkas,
    jenis,
    endpoint,
}: {
    judul: string;
    ringkas: RingkasStok[];
    jenis: 'barang' | 'inventaris';
    endpoint: string;
}) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [terpilih, setTerpilih] = useState<RingkasStok | null>(null);
    const [kegiatan, setKegiatan] = useState('stok_opname');
    const [keterangan, setKeterangan] = useState('');
    const [qty, setQty] = useState('');
    const [alasan, setAlasan] = useState('');
    const [mengirim, setMengirim] = useState(false);
    const [galat, setGalat] = useState('');
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    const simpan = async () => {
        if (!terpilih) return;
        setGalat('');
        setMengirim(true);
        const dasar =
            jenis === 'barang'
                ? {
                      kode_obat: terpilih.kode,
                      obat_penyesuaian: terpilih.nama,
                  }
                : {
                      kode_barang: terpilih.kode,
                      nama_barang: terpilih.nama,
                  };
        try {
            const balasan = await kirimJson<{ message?: string }>(endpoint, {
                ...dasar,
                aktifitas_penyesuaian: kegiatan,
                keterangan_qty_penyesuaian: kegiatan === 'koreksi_manual' ? keterangan : undefined,
                qty_penyesuaian: Number(qty),
                alasan_penyesuaian: alasan,
            });
            setToast({ pesan: balasan.message ?? s.tersimpan, kunci: Date.now() });
            setTerpilih(null);
            setQty('');
            setAlasan('');
            setKeterangan('');
            router.reload();
        } catch (e) {
            setGalat(e instanceof GalatApi ? e.message : s.galatMuat);
        } finally {
            setMengirim(false);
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

            <h1 className="mt-2 text-2xl font-bold">{judul}</h1>
            <p className="mt-1 text-sm text-stone-500">
                {ringkas.length} {s.barang}
            </p>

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
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.totalStok}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {ringkas.map((r) => (
                            <tr key={r.kode} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{r.kode}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{r.nama}</td>
                                <td className="px-4 py-3 text-right font-medium">{r.total_stok}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <button
                                        type="button"
                                        className={btnSecondary}
                                        onClick={() => {
                                            setTerpilih(r);
                                            setGalat('');
                                        }}
                                    >
                                        <i className="fa-solid fa-sliders" aria-hidden="true" />
                                        {s.penyesuaianStok}
                                    </button>
                                </td>
                            </tr>
                        ))}
                        {ringkas.length === 0 ? (
                            <tr>
                                <td colSpan={4} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>

            {terpilih ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setTerpilih(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.penyesuaianStok}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-lg flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {s.penyesuaianStok} — {terpilih.nama}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setTerpilih(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="min-h-0 flex-1 space-y-4 overflow-y-auto px-5 py-4">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label={s.kegiatanPenyesuaian}>
                                    <select
                                        value={kegiatan}
                                        onChange={(e) => setKegiatan(e.target.value)}
                                        className={inputCls}
                                    >
                                        <option value="stok_opname">{s.stokOpname}</option>
                                        <option value="koreksi_manual">{s.koreksiManual}</option>
                                    </select>
                                </Field>
                                {kegiatan === 'koreksi_manual' ? (
                                    <Field label={s.keteranganQty}>
                                        <select
                                            value={keterangan}
                                            onChange={(e) => setKeterangan(e.target.value)}
                                            className={inputCls}
                                        >
                                            <option value="">—</option>
                                            <option value="tambahkan">{s.tambahkan}</option>
                                            <option value="kurangi">{s.kurangi}</option>
                                        </select>
                                    </Field>
                                ) : null}
                                <Field label={s.qtyPenyesuaian}>
                                    <input
                                        type="number"
                                        min={0}
                                        value={qty}
                                        onChange={(e) => setQty(e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.totalStok}>
                                    <input
                                        value={terpilih.total_stok}
                                        readOnly
                                        className={`${inputCls} bg-stone-50 dark:bg-stone-800`}
                                    />
                                </Field>
                                <div className="sm:col-span-2">
                                    <Field label={s.alasanPenyesuaian}>
                                        <input
                                            value={alasan}
                                            onChange={(e) => setAlasan(e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                </div>
                            </div>
                            {galat ? (
                                <p className="flex items-center gap-2 rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
                                    <i className="fa-solid fa-triangle-exclamation" aria-hidden="true" />
                                    {galat}
                                </p>
                            ) : null}
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button
                                type="button"
                                className={btnPrimary}
                                disabled={mengirim}
                                onClick={() => void simpan()}
                            >
                                {mengirim ? s.menyimpan : s.simpan}
                            </button>
                            <button type="button" className={btnSecondary} onClick={() => setTerpilih(null)}>
                                {s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}
