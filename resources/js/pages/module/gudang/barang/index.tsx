import { Link, router, useForm, usePage } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface GudangBarang {
    id: number;
    kode: string;
    nama: string;
    kategori: string | null;
    satuan: string | null;
    formularium: number | null;
    aktif: boolean;
}

interface Props {
    daftar: Paged<GudangBarang>;
    filters: { cari: string };
}

export default function BarangGudang(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const daftar = props.daftar;

    const [kata, setKata] = useState(props.filters.cari);
    const timer = useRef<number | null>(null);
    const [formTerbuka, setFormTerbuka] = useState(false);
    const [editId, setEditId] = useState<number | null>(null);

    const form = useForm({
        kode: '',
        nama: '',
        kategori: '',
        satuan: '',
        formularium: '',
        aktif: true,
    });

    const bukaHalaman = (halaman: number, cari = kata) => {
        const kueri: Record<string, string | number> = { page: halaman };
        if (cari.trim()) kueri.cari = cari.trim();
        router.get('/gudang/barang', kueri, { preserveScroll: true, preserveState: true });
    };

    const bukaTambah = () => {
        setEditId(null);
        form.clearErrors();
        form.setData({ kode: '', nama: '', kategori: '', satuan: '', formularium: '', aktif: true });
        setFormTerbuka(true);
    };

    const bukaUbah = (b: GudangBarang) => {
        setEditId(b.id);
        form.clearErrors();
        form.setData({
            kode: b.kode,
            nama: b.nama,
            kategori: b.kategori ?? '',
            satuan: b.satuan ?? '',
            formularium: b.formularium === null ? '' : String(b.formularium),
            aktif: b.aktif,
        });
        setFormTerbuka(true);
    };

    const kirim = () => {
        form.transform((d) => ({
            ...d,
            formularium: d.formularium === '' ? undefined : Number(d.formularium),
            kategori: d.kategori || undefined,
            satuan: d.satuan || undefined,
        }));
        const pilihan = { onSuccess: () => setFormTerbuka(false), preserveScroll: true };
        if (editId) {
            form.put(`/gudang/barang/${editId}`, pilihan);
        } else {
            form.post('/gudang/barang', pilihan);
        }
    };

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.barang}</h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {daftar.total} {s.barang}
                    </p>
                </div>
                <div className="flex items-center gap-2">
                    <div className="relative">
                        <i
                            className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-base text-stone-400"
                            aria-hidden="true"
                        />
                        <input
                            value={kata}
                            onChange={(e) => {
                                const nilai = e.target.value;
                                setKata(nilai);
                                if (timer.current !== null) window.clearTimeout(timer.current);
                                timer.current = window.setTimeout(() => bukaHalaman(1, nilai), 300);
                            }}
                            placeholder={s.cari}
                            aria-label={s.cari}
                            className={inputCls}
                            style={{ paddingLeft: '2.25rem' }}
                        />
                    </div>
                    <button type="button" className={btnPrimary} onClick={bukaTambah}>
                        <i className="fa-solid fa-plus" aria-hidden="true" />
                        {s.tambah}
                    </button>
                </div>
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
                                {s.kategori}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.satuan}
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
                        {daftar.data.map((b) => (
                            <tr key={b.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{b.kode}</td>
                                <td className="px-4 py-3 font-medium whitespace-nowrap">{b.nama}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{b.kategori ?? '—'}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{b.satuan ?? '—'}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span
                                        className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-medium ${b.aktif ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200' : 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'}`}
                                    >
                                        <span
                                            className={`size-1.5 rounded-full ${b.aktif ? 'bg-emerald-500' : 'bg-stone-400'}`}
                                        />
                                        {b.aktif ? s.aktif : s.nonaktif}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-1.5">
                                        <Link
                                            href={`/gudang/barang/${b.id}/mutasi`}
                                            title={s.mutasiStok}
                                            aria-label={s.mutasiStok}
                                            className="inline-flex size-8 items-center justify-center rounded-md border border-stone-300 bg-white text-xs font-medium text-stone-600 shadow-sm transition-colors hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                        >
                                            <i className="fa-solid fa-arrow-right-arrow-left" aria-hidden="true" />
                                        </Link>
                                        <button
                                            type="button"
                                            onClick={() => bukaUbah(b)}
                                            title={s.ubah}
                                            aria-label={s.ubah}
                                            className="inline-flex size-8 cursor-pointer items-center justify-center rounded-md border border-stone-300 bg-white text-xs font-medium text-stone-600 shadow-sm transition-colors hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                        >
                                            <i className="fa-solid fa-pen" aria-hidden="true" />
                                        </button>
                                    </div>
                                </td>
                            </tr>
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
                        onPilih={(h) => bukaHalaman(h)}
                    />
                </div>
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
                                {editId ? s.ubah : s.tambah} {s.barang}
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
                                <Field label="Kode" error={form.errors.kode}>
                                    <input
                                        value={form.data.kode}
                                        onChange={(e) => form.setData('kode', e.target.value)}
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
                                <Field label={s.satuan} error={form.errors.satuan}>
                                    <input
                                        value={form.data.satuan}
                                        onChange={(e) => form.setData('satuan', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label="Formularium" error={form.errors.formularium}>
                                    <input
                                        type="number"
                                        min={0}
                                        value={form.data.formularium}
                                        onChange={(e) => form.setData('formularium', e.target.value)}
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
                            <button type="button" className={btnPrimary} disabled={form.processing} onClick={kirim}>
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
