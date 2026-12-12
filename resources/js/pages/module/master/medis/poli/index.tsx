import { Form, Link, router, usePage } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { isi, kamus } from '../../../../../bahasa';
import {
    btnPrimary,
    btnSecondary,
    Field,
    Flash,
    inputCls,
    ModalHapus,
    NomorHalaman,
    usePintasanMaster,
} from '../../../../../components/Controls';
import AppLayout from '../../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../../types';

export interface Poli {
    id: number;
    nama: string;
    kode: string;
    jenis: string;
}

interface Props {
    polis: Paged<Poli>;
    filters: { search: string };
}

const ENDPOINT = '/datamaster/medis/poli';
const KOLOM = [
    { key: 'nama', label: 'Nama', labelEn: 'Name' },
    { key: 'kode', label: 'Kode', labelEn: 'Code' },
    { key: 'jenis', label: 'Jenis', labelEn: 'Type' },
] as const;

export default function Poli({ polis, filters }: Props) {
    const [mengubah, setMengubah] = useState<Poli | null>(null);
    const [tambahTerbuka, setTambahTerbuka] = useState(false);
    const [hapusTarget, setHapusTarget] = useState<{ id: number; label: string } | null>(null);
    const [kataCari, setKataCari] = useState(filters.search);
    const timerCari = useRef<number | undefined>(undefined);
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
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    const s = kamus[bahasa];
    const labelKolom = (k: (typeof KOLOM)[number]) => (bahasa === 'en' ? k.labelEn : k.label);

    const hapus = (p: Poli) => {
        setHapusTarget({ id: p.id, label: p.nama });
    };

    const urlHalaman = (halaman: number) =>
        filters.search
            ? `${ENDPOINT}?search=${encodeURIComponent(filters.search)}&page=${halaman}`
            : `${ENDPOINT}?page=${halaman}`;

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-4 text-2xl font-semibold">{s.poli}</h1>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <div className="relative w-full max-w-sm">
                        <i
                            className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-stone-400 text-base"
                            aria-hidden="true"
                        />
                        <input
                            ref={refCari}
                            value={kataCari}
                            onChange={(e) => {
                                const nilai = e.target.value;
                                setKataCari(nilai);
                                window.clearTimeout(timerCari.current);
                                timerCari.current = window.setTimeout(() => {
                                    router.get(ENDPOINT, nilai ? { search: nilai, page: 1 } : { page: 1 }, {
                                        preserveState: true,
                                        preserveScroll: true,
                                        replace: true,
                                    });
                                }, 300);
                            }}
                            placeholder={s.cariPoli}
                            aria-label={s.cariPoli}
                            className={inputCls}
                            style={{ paddingLeft: '2.25rem' }}
                        />
                    </div>
                    <span className="ml-auto shrink-0 text-xs text-stone-500">
                        {isi(s.jumlahData, { n: polis.total ?? polis.data.length })}
                    </span>
                    <button type="button" className={`${btnPrimary} shrink-0`} onClick={() => setTambahTerbuka(true)}>
                        {s.tambahPoli}
                    </button>
                </div>
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nama}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kode}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jenis}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {polis.data.map((p) => (
                            <tr
                                key={p.id}
                                className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-4 py-3 font-medium text-stone-900 dark:text-stone-100">{p.nama}</td>
                                <td className="px-4 py-3">{p.kode}</td>
                                <td className="px-4 py-3">{p.jenis}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-2">
                                        <button
                                            type="button"
                                            className="rounded-md border border-stone-300 bg-white px-3 py-1.5 text-xs font-medium text-stone-700 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                            onClick={() => setMengubah(p)}
                                        >
                                            {s.ubah}
                                        </button>
                                        <button
                                            type="button"
                                            className="rounded-md border border-red-200 bg-red-50 px-3 py-1.5 text-xs font-medium text-red-700 hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300 dark:hover:bg-red-950/70"
                                            onClick={() => hapus(p)}
                                        >
                                            {s.hapus}
                                        </button>
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {polis.data.length === 0 ? (
                            <tr>
                                <td colSpan={4} className="px-4 py-6 text-center text-stone-500">
                                    {s.belumAdaPoli}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex items-center justify-between border-t border-stone-200 px-4 py-3 text-sm text-stone-600">
                    <span>
                        {isi(s.halamanDari, {
                            a: polis.current_page,
                            b: polis.last_page,
                            n: polis.total ?? polis.data.length,
                        })}
                    </span>
                    <span className="flex gap-1.5">
                        {polis.current_page > 1 ? (
                            <Link
                                href={urlHalaman(1)}
                                className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                aria-label={s.keAwal}
                                title={s.keAwal}
                            >
                                <i className="fa-solid fa-angles-left text-sm" aria-hidden="true" />
                            </Link>
                        ) : (
                            <span
                                className="inline-flex items-center justify-center rounded-md border border-stone-200 bg-white p-2 text-stone-300 dark:border-stone-800 dark:bg-stone-900 dark:text-stone-600"
                                aria-disabled="true"
                            >
                                <i className="fa-solid fa-angles-left text-sm" aria-hidden="true" />
                            </span>
                        )}
                        {polis.current_page > 1 ? (
                            <Link
                                href={urlHalaman(polis.current_page - 1)}
                                className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                aria-label={s.sebelumnya}
                                title={s.sebelumnya}
                            >
                                <i className="fa-solid fa-chevron-left text-sm" aria-hidden="true" />
                            </Link>
                        ) : (
                            <span
                                className="inline-flex items-center justify-center rounded-md border border-stone-200 bg-white p-2 text-stone-300 dark:border-stone-800 dark:bg-stone-900 dark:text-stone-600"
                                aria-disabled="true"
                            >
                                <i className="fa-solid fa-chevron-left text-sm" aria-hidden="true" />
                            </span>
                        )}
                        <NomorHalaman
                            aktif={polis.current_page}
                            total={polis.last_page}
                            onPilih={(n) => router.visit(urlHalaman(n))}
                        />
                        {polis.current_page < polis.last_page ? (
                            <Link
                                href={urlHalaman(polis.current_page + 1)}
                                className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                aria-label={s.berikutnya}
                                title={s.berikutnya}
                            >
                                <i className="fa-solid fa-chevron-right text-sm" aria-hidden="true" />
                            </Link>
                        ) : (
                            <span
                                className="inline-flex items-center justify-center rounded-md border border-stone-200 bg-white p-2 text-stone-300 dark:border-stone-800 dark:bg-stone-900 dark:text-stone-600"
                                aria-disabled="true"
                            >
                                <i className="fa-solid fa-chevron-right text-sm" aria-hidden="true" />
                            </span>
                        )}
                        {polis.current_page < polis.last_page ? (
                            <Link
                                href={urlHalaman(polis.last_page)}
                                className="inline-flex items-center justify-center rounded-md border border-stone-300 bg-white p-2 text-stone-700 shadow-sm hover:bg-stone-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                aria-label={s.keAkhir}
                                title={s.keAkhir}
                            >
                                <i className="fa-solid fa-angles-right text-sm" aria-hidden="true" />
                            </Link>
                        ) : (
                            <span
                                className="inline-flex items-center justify-center rounded-md border border-stone-200 bg-white p-2 text-stone-300 dark:border-stone-800 dark:bg-stone-900 dark:text-stone-600"
                                aria-disabled="true"
                            >
                                <i className="fa-solid fa-angles-right text-sm" aria-hidden="true" />
                            </span>
                        )}
                    </span>
                </div>
            </section>

            {mengubah ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setMengubah(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.ubahPoli}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.ubahPoli}</h2>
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
                            action={`${ENDPOINT}/${mengubah.id}`}
                            method="put"
                            className="flex min-h-0 flex-col"
                            onSuccess={() => setMengubah(null)}
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                                        {KOLOM.map((k) => (
                                            <Field key={k.key} label={labelKolom(k)} error={errors[k.key]}>
                                                <input
                                                    name={k.key}
                                                    required
                                                    defaultValue={mengubah[k.key]}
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
                judul={isi(s.hapusJudul, { judul: `${s.poli} ${hapusTarget?.label ?? ''}` })}
                keterangan={s.hapusKeterangan}
                labelBatal={s.batal}
                labelHapus={s.hapus}
                onBatal={() => setHapusTarget(null)}
                onYa={() => {
                    if (hapusTarget)
                        router.delete(`${ENDPOINT}/${hapusTarget.id}`, {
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
                        aria-label={s.tambahPoli}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.tambahPoli}</h2>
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
                            action={ENDPOINT}
                            method="post"
                            className="flex min-h-0 flex-col"
                            onSuccess={() => setTambahTerbuka(false)}
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                                        {KOLOM.map((k) => (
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
