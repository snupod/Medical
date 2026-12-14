import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type FormEvent, type ReactNode } from 'react';

import { isi, kamus, type Kunci } from '../bahasa';
import AppLayout from '../layouts/AppLayout';
import type { SharedProps } from '../types';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ModalHapus, usePintasanMaster } from './Controls';

export type BarisLayanan = { id: number; [kunci: string]: unknown };

export interface OpsiLayanan {
    nilai: string | number;
    label: string;
}

export interface FieldLayanan {
    kunci: string;
    label: string;
    labelEn?: string;
    tipe: 'teks' | 'angka' | 'tanggal' | 'select' | 'checkbox' | 'textarea';
    opsi?: OpsiLayanan[] | (() => OpsiLayanan[]);
    wajib?: boolean;
    maks?: number;
    min?: number;
    langkah?: string;
    placeholder?: string;
    kosongLabel?: string;
    awal?: string | number | boolean | (() => string | number | boolean);
}

export interface KolomLayanan {
    kunci: string;
    label: string;
    labelEn?: string;
    format?: (baris: BarisLayanan) => string;
}

interface Props {
    judul: string;
    judulEn?: string;
    endpoint: string;
    izinKelola: string;
    daftar: BarisLayanan[];
    filters: { q: string };
    fields: FieldLayanan[];
    kolom: KolomLayanan[];
    labelBaris?: (baris: BarisLayanan) => string;
    aksiTambahan?: (baris: BarisLayanan, s: Record<Kunci, string>) => ReactNode;
}

type NilaiForm = string | boolean;
type FormState = Record<string, NilaiForm>;

/** Nilai sel baris (unknown) menjadi teks aman; objek/array/null menjadi ''. */
export const teksBaris = (v: unknown): string =>
    typeof v === 'string' ? v : typeof v === 'number' || typeof v === 'boolean' ? String(v) : '';

const opsiDari = (f: FieldLayanan): OpsiLayanan[] => (typeof f.opsi === 'function' ? f.opsi() : (f.opsi ?? []));

const nilaiAwalField = (f: FieldLayanan, baris?: BarisLayanan): NilaiForm => {
    if (baris) {
        const v = baris[f.kunci];
        if (f.tipe === 'checkbox') return v === true;
        if (v === null || v === undefined) return '';
        return f.tipe === 'tanggal' ? teksBaris(v).slice(0, 10) : teksBaris(v);
    }
    const awal = typeof f.awal === 'function' ? f.awal() : f.awal;
    if (f.tipe === 'checkbox') return awal === true;
    return awal === undefined || awal === null ? '' : String(awal);
};

/**
 * CRUD bersama enam layanan operasional: cari `q` (debounce), tabel ramping,
 * modal tambah/ubah lewat POST (bukan PUT), hapus lewat ModalHapus.
 * Tombol kelola hanya tampil bila `izinKelola` ada di auth.permissions.
 */
export default function CrudLayanan({
    judul,
    judulEn,
    endpoint,
    izinKelola,
    daftar,
    filters,
    fields,
    kolom,
    labelBaris,
    aksiTambahan,
}: Props) {
    const bahasa = usePage<SharedProps>().props.tampilan.bahasa;
    const boleh = usePage<SharedProps>().props.auth.permissions.includes(izinKelola);
    const s = kamus[bahasa];
    const judulTampil = bahasa === 'en' && judulEn ? judulEn : judul;
    const labelField = (f: FieldLayanan) => (bahasa === 'en' && f.labelEn ? f.labelEn : f.label);
    const labelKolom = (k: KolomLayanan) => (bahasa === 'en' && k.labelEn ? k.labelEn : k.label);

    const [kata, setKata] = useState(filters.q ?? '');
    const timerCari = useRef<number | undefined>(undefined);
    const refCari = useRef<HTMLInputElement>(null);
    const [modal, setModal] = useState<{ mode: 'tambah' } | { mode: 'ubah'; baris: BarisLayanan } | null>(null);
    const [form, setForm] = useState<FormState>({});
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [proses, setProses] = useState(false);
    const [hapusTarget, setHapusTarget] = useState<{ id: number; label: string } | null>(null);

    useEffect(() => () => window.clearTimeout(timerCari.current), []);

    const bukaTambah = () => {
        setForm(Object.fromEntries(fields.map((f) => [f.kunci, nilaiAwalField(f)])));
        setGalat({});
        setModal({ mode: 'tambah' });
    };
    const bukaUbah = (baris: BarisLayanan) => {
        setForm(Object.fromEntries(fields.map((f) => [f.kunci, nilaiAwalField(f, baris)])));
        setGalat({});
        setModal({ mode: 'ubah', baris });
    };
    usePintasanMaster({
        onTambah: () => {
            if (boleh) bukaTambah();
        },
        onEscape: () => {
            setModal(null);
            setHapusTarget(null);
        },
        refCari,
    });

    const setNilai = (kunci: string, nilai: NilaiForm) => setForm((lama) => ({ ...lama, [kunci]: nilai }));

    const kirim = (e: FormEvent) => {
        e.preventDefault();
        if (proses || !modal) return;
        const data: Record<string, string | number | boolean | null> = {};
        for (const f of fields) {
            const v = form[f.kunci];
            if (f.tipe === 'checkbox') {
                data[f.kunci] = v === true;
            } else if (f.tipe === 'angka') {
                data[f.kunci] = v === '' || v === undefined ? null : Number(v);
            } else if (f.tipe === 'select') {
                const numerik = opsiDari(f).some((o) => typeof o.nilai === 'number');
                data[f.kunci] = v === '' || v === undefined ? null : numerik ? Number(v) : String(v);
            } else {
                data[f.kunci] = v === '' || v === undefined ? (f.wajib ? '' : null) : String(v);
            }
        }
        setProses(true);
        setGalat({});
        router.post(modal.mode === 'ubah' ? `${endpoint}/${modal.baris.id}` : endpoint, data, {
            preserveScroll: true,
            onError: (err) => setGalat(err),
            onSuccess: () => setModal(null),
            onFinish: () => setProses(false),
        });
    };

    const selTampil = (b: BarisLayanan, k: KolomLayanan): string => {
        if (k.format) return k.format(b);
        const v = b[k.kunci];
        if (v === null || v === undefined || v === '') return '—';
        if (typeof v === 'boolean') return v ? s.ya : s.tidakPunya;
        if (typeof v === 'object') return '—';
        return teksBaris(v);
    };

    const labelDari = (b: BarisLayanan): string =>
        labelBaris
            ? labelBaris(b)
            : teksBaris(b.nama_ruang ?? b.nama_paket ?? b.nama ?? b.nopol ?? b.jenis_linen ?? b.komponen) ||
              String(b.id);

    const isian = (f: FieldLayanan) => {
        const nilai = form[f.kunci] ?? (f.tipe === 'checkbox' ? false : '');
        if (f.tipe === 'checkbox') {
            return (
                <input
                    type="checkbox"
                    checked={nilai === true}
                    onChange={(e) => setNilai(f.kunci, e.target.checked)}
                    className="size-4 rounded border-stone-300 accent-brand"
                />
            );
        }
        if (f.tipe === 'textarea') {
            return (
                <textarea
                    value={String(nilai)}
                    onChange={(e) => setNilai(f.kunci, e.target.value)}
                    required={f.wajib}
                    maxLength={f.maks}
                    placeholder={f.placeholder}
                    rows={3}
                    className={inputCls}
                />
            );
        }
        if (f.tipe === 'select') {
            return (
                <select
                    value={String(nilai)}
                    onChange={(e) => setNilai(f.kunci, e.target.value)}
                    required={f.wajib}
                    className={inputCls}
                >
                    <option value="">{f.kosongLabel ?? s.pilih}</option>
                    {opsiDari(f).map((o) => (
                        <option key={String(o.nilai)} value={String(o.nilai)}>
                            {o.label}
                        </option>
                    ))}
                </select>
            );
        }
        return (
            <input
                type={f.tipe === 'angka' ? 'number' : f.tipe === 'tanggal' ? 'date' : 'text'}
                value={String(nilai)}
                onChange={(e) => setNilai(f.kunci, e.target.value)}
                required={f.wajib}
                maxLength={f.tipe === 'teks' ? f.maks : undefined}
                min={f.min}
                step={f.langkah}
                placeholder={f.placeholder}
                className={inputCls}
            />
        );
    };

    const th =
        'px-3 py-2.5 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';
    const btnUbah =
        'rounded-md border border-stone-300 bg-white px-2.5 py-1 text-xs font-medium text-stone-700 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700';
    const btnHapus =
        'rounded-md border border-red-200 bg-red-50 px-2.5 py-1 text-xs font-medium text-red-700 hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300 dark:hover:bg-red-950/70';

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-4 text-2xl font-semibold">{judulTampil}</h1>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center gap-3 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <div className="relative w-full max-w-sm">
                        <i
                            className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-stone-400 text-base"
                            aria-hidden="true"
                        />
                        <input
                            ref={refCari}
                            value={kata}
                            onChange={(e) => {
                                const nilai = e.target.value;
                                setKata(nilai);
                                window.clearTimeout(timerCari.current);
                                timerCari.current = window.setTimeout(() => {
                                    router.get(endpoint, nilai.trim() ? { q: nilai.trim() } : {}, {
                                        preserveState: true,
                                        preserveScroll: true,
                                        replace: true,
                                    });
                                }, 300);
                            }}
                            placeholder={s.cariUmum}
                            aria-label={s.cariUmum}
                            className={inputCls}
                            style={{ paddingLeft: '2.25rem' }}
                        />
                    </div>
                    <span className="ml-auto shrink-0 text-xs text-stone-500">
                        {isi(s.jumlahData, { n: daftar.length })}
                    </span>
                    {boleh ? (
                        <button type="button" className={`${btnPrimary} shrink-0`} onClick={bukaTambah}>
                            {s.tambah} {judulTampil}
                        </button>
                    ) : null}
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            {kolom.map((k) => (
                                <th key={k.kunci} className={th}>
                                    {labelKolom(k)}
                                </th>
                            ))}
                            {boleh ? <th className={`${th} text-right`}>{s.aksi}</th> : null}
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {daftar.map((b) => (
                            <tr
                                key={b.id}
                                className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                {kolom.map((k, i) => (
                                    <td
                                        key={k.kunci}
                                        className={
                                            i === 0
                                                ? 'px-3 py-2.5 font-medium break-words text-stone-900 dark:text-stone-100'
                                                : 'px-3 py-2.5 break-words'
                                        }
                                    >
                                        {selTampil(b, k)}
                                    </td>
                                ))}
                                {boleh ? (
                                    <td className="px-3 py-2.5 text-right">
                                        <div className="flex flex-wrap justify-end gap-1.5">
                                            {aksiTambahan?.(b, s)}
                                            <button type="button" className={btnUbah} onClick={() => bukaUbah(b)}>
                                                {s.ubah}
                                            </button>
                                            <button
                                                type="button"
                                                className={btnHapus}
                                                onClick={() => setHapusTarget({ id: b.id, label: labelDari(b) })}
                                            >
                                                {s.hapus}
                                            </button>
                                        </div>
                                    </td>
                                ) : null}
                            </tr>
                        ))}
                        {daftar.length === 0 ? (
                            <tr>
                                <td
                                    colSpan={kolom.length + (boleh ? 1 : 0)}
                                    className="px-4 py-6 text-center text-stone-500"
                                >
                                    {s.belumAdaDataJudul}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>

            {modal ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setModal(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={`${modal.mode === 'ubah' ? s.ubah : s.tambah} ${judulTampil}`}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {modal.mode === 'ubah' ? s.ubah : s.tambah} {judulTampil}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setModal(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <form onSubmit={kirim} className="flex min-h-0 flex-col">
                            <div className="grid gap-4 overflow-y-auto px-5 py-4 sm:grid-cols-2">
                                {fields.map((f) => (
                                    <div key={f.kunci} className={f.tipe === 'textarea' ? 'sm:col-span-2' : undefined}>
                                        <Field label={labelField(f)} error={galat[f.kunci]}>
                                            {isian(f)}
                                        </Field>
                                    </div>
                                ))}
                            </div>
                            <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                                <button type="submit" className={btnPrimary} disabled={proses}>
                                    {proses ? s.menyimpan : modal.mode === 'ubah' ? s.simpan : s.tambah}
                                </button>
                                <button type="button" className={btnSecondary} onClick={() => setModal(null)}>
                                    {s.batal}
                                </button>
                            </div>
                        </form>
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
        </AppLayout>
    );
}
