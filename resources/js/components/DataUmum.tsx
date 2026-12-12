import { Form, router } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { isi, kamus, type Bahasa } from '../bahasa';
import AppLayout from '../layouts/AppLayout';
import {
    btnPrimary,
    btnSecondary,
    Field,
    Flash,
    inputCls,
    ModalHapus,
    NomorHalaman,
    usePintasanMaster,
} from './Controls';

export interface Kolom {
    key: string;
    label: string;
    labelEn?: string;
}

export type Baris = { id: number; [kunci: string]: string | number | null };

interface Props {
    judul: string;
    judulEn?: string;
    bahasa: Bahasa;
    endpoint: string;
    baris: Baris[];
    kolom: Kolom[];
}

/** CRUD data umum satu pola untuk semua tabel satu/dua kolom di master (backend `data_umum.rs`). */
export default function DataUmum({ judul, judulEn, bahasa, endpoint, baris, kolom }: Props) {
    const [mengubah, setMengubah] = useState<number | null>(null);
    const [tambahTerbuka, setTambahTerbuka] = useState(false);
    const [hapusTarget, setHapusTarget] = useState<{ id: number; label: string } | null>(null);
    const [kueri, setKueri] = useState('');
    const refCari = useRef<HTMLInputElement>(null);
    usePintasanMaster({
        onTambah: () => setTambahTerbuka(true),
        onEscape: () => {
            setTambahTerbuka(false);
            setMengubah(null);
            setHapusTarget(null);
        },
        refCari,
    });
    const tampilBaris = baris.filter((b) =>
        kolom.some((k) =>
            String(b[k.key] ?? '')
                .toLowerCase()
                .includes(kueri.trim().toLowerCase()),
        ),
    );
    const [halaman, setHalaman] = useState(1);
    const totalHalaman = Math.max(1, Math.ceil(tampilBaris.length / 10));
    const halamanAman = Math.min(halaman, totalHalaman);
    const barisHalaman = tampilBaris.slice((halamanAman - 1) * 10, halamanAman * 10);
    const s = kamus[bahasa];
    const judulTampil = bahasa === 'en' && judulEn ? judulEn : judul;
    const labelKolom = (k: Kolom) => (bahasa === 'en' && k.labelEn ? k.labelEn : k.label);

    const hapus = (id: number) => {
        const barisTarget = baris.find((b) => b.id === id);
        setHapusTarget({ id, label: String(barisTarget?.nama ?? id) });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-4 text-2xl font-semibold">{judulTampil}</h1>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <div className="relative w-full max-w-sm">
                        <i
                            className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-stone-400 text-base"
                            aria-hidden="true"
                        />
                        <input
                            ref={refCari}
                            value={kueri}
                            onChange={(e) => {
                                setKueri(e.target.value);
                                setHalaman(1);
                            }}
                            placeholder={s.cariUmum}
                            aria-label={s.cariUmum}
                            className={inputCls}
                            style={{ paddingLeft: '2.25rem' }}
                        />
                    </div>
                    <span className="ml-auto shrink-0 text-xs text-stone-500">
                        {isi(s.jumlahData, { n: tampilBaris.length })}
                    </span>
                    <button type="button" className={`${btnPrimary} shrink-0`} onClick={() => setTambahTerbuka(true)}>
                        {s.tambah} {judulTampil}
                    </button>
                </div>
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            {kolom.map((k) => (
                                <th
                                    key={k.key}
                                    className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400"
                                >
                                    {labelKolom(k)}
                                </th>
                            ))}
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {barisHalaman.map((b) => (
                            <tr
                                key={b.id}
                                className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                {kolom.map((k, i) => (
                                    <td
                                        key={k.key}
                                        className={
                                            i === 0
                                                ? 'px-4 py-3 font-medium text-stone-900 dark:text-stone-100'
                                                : 'px-4 py-3'
                                        }
                                    >
                                        {String(b[k.key] ?? '')}
                                    </td>
                                ))}
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-2">
                                        <button
                                            type="button"
                                            className="rounded-md border border-stone-300 bg-white px-3 py-1.5 text-xs font-medium text-stone-700 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                            onClick={() => setMengubah(b.id)}
                                        >
                                            {s.ubah}
                                        </button>
                                        <button
                                            type="button"
                                            className="rounded-md border border-red-200 bg-red-50 px-3 py-1.5 text-xs font-medium text-red-700 hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300 dark:hover:bg-red-950/70"
                                            onClick={() => hapus(b.id)}
                                        >
                                            {s.hapus}
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {tampilBaris.length === 0 ? (
                            <tr>
                                <td colSpan={kolom.length + 1} className="px-4 py-6 text-center text-stone-500">
                                    {baris.length === 0
                                        ? s.belumAdaDataJudul
                                        : isi(s.tidakAdaHasil, { kueri: kueri.trim() })}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex items-center justify-between border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>{isi(s.halamanDari, { a: halamanAman, b: totalHalaman, n: tampilBaris.length })}</span>
                    <span className="flex gap-1.5">
                        <button
                            type="button"
                            className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                            disabled={halamanAman <= 1}
                            onClick={() => setHalaman(1)}
                            aria-label={s.keAwal}
                            title={s.keAwal}
                        >
                            <i className="fa-solid fa-angles-left text-sm" aria-hidden="true" />
                        </button>
                        <button
                            type="button"
                            className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                            disabled={halamanAman <= 1}
                            onClick={() => setHalaman((h) => Math.max(1, h - 1))}
                            aria-label={s.sebelumnya}
                            title={s.sebelumnya}
                        >
                            <i className="fa-solid fa-chevron-left text-sm" aria-hidden="true" />
                        </button>
                        <NomorHalaman aktif={halamanAman} total={totalHalaman} onPilih={setHalaman} />
                        <button
                            type="button"
                            className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                            disabled={halamanAman >= totalHalaman}
                            onClick={() => setHalaman((h) => Math.min(totalHalaman, h + 1))}
                            aria-label={s.berikutnya}
                            title={s.berikutnya}
                        >
                            <i className="fa-solid fa-chevron-right text-sm" aria-hidden="true" />
                        </button>
                        <button
                            type="button"
                            className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                            disabled={halamanAman >= totalHalaman}
                            onClick={() => setHalaman(totalHalaman)}
                            aria-label={s.keAkhir}
                            title={s.keAkhir}
                        >
                            <i className="fa-solid fa-angles-right text-sm" aria-hidden="true" />
                        </button>
                    </span>
                </div>
            </section>

            {mengubah !== null ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setMengubah(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={`${s.ubah} ${judulTampil}`}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {s.ubah} {judulTampil}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setMengubah(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <Form
                            action={`${endpoint}/${mengubah}`}
                            method="put"
                            className="flex min-h-0 flex-col"
                            onSuccess={() => setMengubah(null)}
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                                        {kolom.map((k) => (
                                            <Field key={k.key} label={labelKolom(k)} error={errors[k.key]}>
                                                <input
                                                    name={k.key}
                                                    required
                                                    defaultValue={String(
                                                        baris.find((b) => b.id === mengubah)?.[k.key] ?? '',
                                                    )}
                                                    className={inputCls}
                                                />
                                            </Field>
                                        ))}
                                    </div>
                                    <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                                        <button type="submit" className={btnPrimary} disabled={processing}>
                                            {processing ? s.menyimpan : s.simpan}
                                        </button>
                                        <button
                                            type="button"
                                            className={btnSecondary}
                                            onClick={() => setMengubah(null)}
                                        >
                                            {s.batal}
                                        </button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </div>
                </div>
            ) : null}

            <ModalHapus
                terbuka={hapusTarget !== null}
                judul={isi(s.hapusJudul, { judul: `${judulTampil} ${hapusTarget?.label ?? ''}` })}
                keterangan={s.hapusKeterangan}
                labelBatal={s.batal}
                labelHapus={s.hapus}
                onBatal={() => setHapusTarget(null)}
                onYa={() => {
                    if (hapusTarget)
                        router.delete(`${endpoint}/${hapusTarget.id}`, {
                            preserveScroll: true,
                            onSuccess: () => setHapusTarget(null),
                        });
                }}
            />

            {tambahTerbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setTambahTerbuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={`${s.tambah} ${judulTampil}`}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {s.tambah} {judulTampil}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setTambahTerbuka(false)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <Form
                            action={endpoint}
                            method="post"
                            className="flex min-h-0 flex-col"
                            onSuccess={() => setTambahTerbuka(false)}
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                                        {kolom.map((k) => (
                                            <Field key={k.key} label={labelKolom(k)} error={errors[k.key]}>
                                                <input name={k.key} required className={inputCls} />
                                            </Field>
                                        ))}
                                    </div>
                                    <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                                        <button type="submit" className={btnPrimary} disabled={processing}>
                                            {processing ? s.menyimpan : s.tambah}
                                        </button>
                                        <button
                                            type="button"
                                            className={btnSecondary}
                                            onClick={() => setTambahTerbuka(false)}
                                        >
                                            {s.batal}
                                        </button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}
