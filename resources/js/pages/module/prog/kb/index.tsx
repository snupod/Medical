import { router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { ambilJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface BarisKb {
    id: number;
    pasien_id: number | null;
    nama_pasien: string;
    no_rm: string;
    metode: string;
    tanggal_pasang: string;
    kontrol_berikutnya: string | null;
    status: string | null;
}

interface PasienPilihan {
    id: number;
    nama: string;
    no_rm: string;
    nik: string | null;
    no_bpjs: string | null;
}

interface Props {
    daftar: BarisKb[];
    filter: { status?: string | null; metode?: string | null };
}

const METODE = ['IUD', 'implant', 'suntik', 'pil', 'kondom', 'MOP', 'MOW'];

export default function Kb(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [kata, setKata] = useState('');
    const [hasil, setHasil] = useState<PasienPilihan[]>([]);
    const [pasien, setPasien] = useState<PasienPilihan | null>(null);
    const timer = useRef<number | null>(null);

    const form = useForm({ pasien_id: '', metode: 'IUD', tanggal_pasang: '', kontrol_berikutnya: '', status: '' });
    const [kbId, setKbId] = useState<number | null>(null);
    const formKontrol = useForm({ tanggal: '' });

    useEffect(() => {
        if (pasien) return;
        if (timer.current !== null) window.clearTimeout(timer.current);
        timer.current = window.setTimeout(() => {
            void (async () => {
                try {
                    const balasan = await ambilJson<{ success: boolean; data: PasienPilihan[] }>(
                        `/api/master/pasien/search?search=${encodeURIComponent(kata.trim())}&limit=20`,
                    );
                    setHasil(balasan.data);
                } catch {
                    setHasil([]);
                }
            })();
        }, 300);
        return () => {
            if (timer.current !== null) window.clearTimeout(timer.current);
        };
    }, [kata, pasien]);

    const statuses = [...new Set(props.daftar.map((d) => d.status).filter(Boolean))] as string[];

    const kirim = () => {
        form.transform((d) => ({
            ...d,
            pasien_id: Number(d.pasien_id),
            kontrol_berikutnya: d.kontrol_berikutnya || undefined,
            status: d.status || undefined,
        }));
        form.post('/prog/kb', {
            preserveScroll: true,
            onSuccess: () => {
                setPasien(null);
                setKata('');
                form.reset();
            },
        });
    };

    const kirimKontrol = () => {
        if (kbId === null) return;
        formKontrol.post(`/prog/kb/${kbId}/kontrol`, {
            preserveScroll: true,
            onSuccess: () => setKbId(null),
        });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.pesertaKb}</h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="flex items-center gap-2 font-semibold">
                    <i className="fa-solid fa-user-plus text-teal-600" aria-hidden="true" />
                    {s.pesertaKb}
                </h2>
                {pasien ? (
                    <div className="mt-4 flex flex-wrap items-center gap-3 rounded-lg border border-teal-200 bg-teal-50/60 px-4 py-3 dark:border-teal-900 dark:bg-teal-950/30">
                        <div className="min-w-0 flex-1">
                            <p className="truncate font-medium">{pasien.nama}</p>
                            <p className="text-xs text-stone-500">{pasien.no_rm}</p>
                        </div>
                        <button
                            type="button"
                            onClick={() => {
                                setPasien(null);
                                setKata('');
                                form.setData('pasien_id', '');
                            }}
                            className="cursor-pointer text-xs font-medium text-teal-700 hover:text-teal-800 dark:text-teal-300"
                        >
                            {s.ganti}
                        </button>
                    </div>
                ) : (
                    <>
                        <div className="relative mt-4 max-w-md">
                            <i
                                className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-base text-stone-400"
                                aria-hidden="true"
                            />
                            <input
                                value={kata}
                                onChange={(e) => setKata(e.target.value)}
                                placeholder={s.cariPasien}
                                aria-label={s.cariPasien}
                                className={inputCls}
                                style={{ paddingLeft: '2.25rem' }}
                            />
                        </div>
                        <div className="mt-2 max-w-md rounded-md border border-stone-200 dark:border-stone-800">
                            {hasil.map((p) => (
                                <button
                                    key={p.id}
                                    type="button"
                                    onClick={() => {
                                        setPasien(p);
                                        form.setData('pasien_id', String(p.id));
                                    }}
                                    className="block w-full cursor-pointer border-b border-stone-100 px-3 py-2 text-left last:border-0 hover:bg-stone-50 dark:border-stone-800 dark:hover:bg-stone-800"
                                >
                                    <span className="block text-sm font-medium">{p.nama}</span>
                                    <span className="block text-xs text-stone-500">{p.no_rm}</span>
                                </button>
                            ))}
                            {hasil.length === 0 ? (
                                <p className="px-3 py-3 text-center text-sm text-stone-500">{s.kosong}</p>
                            ) : null}
                        </div>
                    </>
                )}
                <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <Field label={s.metodeKb} error={form.errors.metode}>
                        <select
                            value={form.data.metode}
                            onChange={(e) => form.setData('metode', e.target.value)}
                            className={inputCls}
                        >
                            {METODE.map((m) => (
                                <option key={m} value={m}>
                                    {m}
                                </option>
                            ))}
                        </select>
                    </Field>
                    <Field label={s.tanggalPasang} error={form.errors.tanggal_pasang}>
                        <input
                            type="date"
                            value={form.data.tanggal_pasang}
                            onChange={(e) => form.setData('tanggal_pasang', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.kontrolBerikutnya} error={form.errors.kontrol_berikutnya}>
                        <input
                            type="date"
                            value={form.data.kontrol_berikutnya}
                            onChange={(e) => form.setData('kontrol_berikutnya', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.status} error={form.errors.status}>
                        <input
                            value={form.data.status}
                            onChange={(e) => form.setData('status', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                </div>
                <div className="mt-5 flex justify-end">
                    <button type="button" className={btnPrimary} disabled={form.processing || !pasien} onClick={kirim}>
                        {form.processing ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <h2 className="text-sm font-semibold">
                        {props.daftar.length} {s.pesertaKb}
                    </h2>
                    <select
                        aria-label={s.status}
                        defaultValue={props.filter.status ?? ''}
                        onChange={(e) =>
                            router.get('/prog/kb', e.target.value ? { status: e.target.value } : {}, {
                                preserveScroll: true,
                                preserveState: true,
                            })
                        }
                        className={`${inputCls} w-auto`}
                    >
                        <option value="">{s.semua}</option>
                        {statuses.map((st) => (
                            <option key={st} value={st}>
                                {st}
                            </option>
                        ))}
                    </select>
                </div>
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.pasien}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.metodeKb}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tanggalPasang}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kontrolBerikutnya}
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
                        {props.daftar.map((d) => (
                            <tr key={d.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 whitespace-nowrap">
                                    <p className="font-medium">{d.nama_pasien}</p>
                                    <p className="font-mono text-xs text-stone-500">{d.no_rm}</p>
                                </td>
                                <td className="px-4 py-3 whitespace-nowrap">{d.metode}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{d.tanggal_pasang}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{d.kontrol_berikutnya ?? '—'}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">{d.status ?? '—'}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <button
                                        type="button"
                                        className={btnSecondary}
                                        onClick={() => {
                                            setKbId(d.id);
                                            formKontrol.clearErrors();
                                        }}
                                    >
                                        <i className="fa-solid fa-calendar-check" aria-hidden="true" />
                                        {s.kontrolBerikutnya}
                                    </button>
                                </td>
                            </tr>
                        ))}
                        {props.daftar.length === 0 ? (
                            <tr>
                                <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>

            {kbId !== null ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setKbId(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.kontrolBerikutnya}
                        className="flex w-full max-w-md flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.kontrolBerikutnya}</h2>
                            <button
                                type="button"
                                onClick={() => setKbId(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="px-5 py-4">
                            <Field label={s.tanggal} error={formKontrol.errors.tanggal}>
                                <input
                                    type="date"
                                    value={formKontrol.data.tanggal}
                                    onChange={(e) => formKontrol.setData('tanggal', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button
                                type="button"
                                className={btnPrimary}
                                disabled={formKontrol.processing}
                                onClick={kirimKontrol}
                            >
                                {formKontrol.processing ? s.menyimpan : s.simpan}
                            </button>
                            <button type="button" className={btnSecondary} onClick={() => setKbId(null)}>
                                {s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}
