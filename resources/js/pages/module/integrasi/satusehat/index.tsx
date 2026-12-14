import { router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { ambilJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface BarisAntrean {
    id: number;
    sistem: string;
    jenis: string;
    periode_awal: string;
    periode_akhir: string | null;
    status_request: string;
    kode_http: number | null;
    percobaan: number;
    kirim_pada: string | null;
}

interface PasienPilihan {
    id: number;
    nama: string;
    no_rm: string;
    nik: string | null;
    no_bpjs: string | null;
}

interface Props {
    antrean: Paged<BarisAntrean>;
    token: boolean;
}

export default function SatuSehat(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const antrean = props.antrean;

    const formSusun = useForm({ sistem: 'kemkes', jenis: '', periode_awal: '', periode_akhir: '' });
    const formPasien = useForm({ pasien_id: '' });

    const [kataPasien, setKataPasien] = useState('');
    const [hasilPasien, setHasilPasien] = useState<PasienPilihan[]>([]);
    const [pasienTerpilih, setPasienTerpilih] = useState<PasienPilihan | null>(null);
    const timerCari = useRef<number | null>(null);

    useEffect(() => {
        if (pasienTerpilih) return;
        if (timerCari.current !== null) window.clearTimeout(timerCari.current);
        timerCari.current = window.setTimeout(() => {
            void (async () => {
                try {
                    const balasan = await ambilJson<{ success: boolean; data: PasienPilihan[] }>(
                        `/api/master/pasien/search?search=${encodeURIComponent(kataPasien.trim())}&limit=20`,
                    );
                    setHasilPasien(balasan.data);
                } catch {
                    setHasilPasien([]);
                }
            })();
        }, 300);
        return () => {
            if (timerCari.current !== null) window.clearTimeout(timerCari.current);
        };
    }, [kataPasien, pasienTerpilih]);

    const kirimSusun = () => {
        formSusun.transform((d) => ({
            ...d,
            periode_akhir: d.periode_akhir === '' ? undefined : d.periode_akhir,
        }));
        formSusun.post('/integrasi/satu-sehat/antrean', {
            preserveScroll: true,
            onSuccess: () => formSusun.reset(),
        });
    };

    const kirimPasien = () => {
        if (!pasienTerpilih) return;
        formPasien.setData('pasien_id', String(pasienTerpilih.id));
        formPasien.post('/integrasi/satu-sehat/pasien', {
            preserveScroll: true,
            onSuccess: () => {
                setPasienTerpilih(null);
                setKataPasien('');
            },
        });
    };

    const kelasStatus = (status: string) =>
        status === 'berhasil' || status === 'selesai'
            ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
            : status === 'gagal'
              ? 'bg-red-50 text-red-700 dark:bg-red-950/40 dark:text-red-200'
              : 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200';

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                        <i className="fa-solid fa-satellite-dish text-teal-600" aria-hidden="true" />
                        Satu Sehat
                    </h1>
                    <p className="mt-1 text-sm text-stone-500">{s.sistem}</p>
                </div>
                <span
                    className={`inline-flex items-center gap-1.5 rounded-full px-3 py-1.5 text-xs font-medium ${
                        props.token
                            ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
                            : 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'
                    }`}
                >
                    <span className={`size-1.5 rounded-full ${props.token ? 'bg-emerald-500' : 'bg-stone-400'}`} />
                    Token Satu Sehat: {props.token ? s.aktif : s.nonaktif}
                </span>
            </div>

            <div className="mt-4 grid items-start gap-4 lg:grid-cols-2">
                <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="font-semibold">{s.susunLaporan}</h2>
                    <div className="mt-4 grid gap-4 sm:grid-cols-2">
                        <Field label={s.sistem} error={formSusun.errors.sistem}>
                            <select
                                value={formSusun.data.sistem}
                                onChange={(e) => formSusun.setData('sistem', e.target.value)}
                                className={inputCls}
                            >
                                <option value="kemkes">Kemkes</option>
                                <option value="satusehat">Satu Sehat</option>
                            </select>
                        </Field>
                        <Field label={s.jenisLaporan} error={formSusun.errors.jenis}>
                            <input
                                value={formSusun.data.jenis}
                                onChange={(e) => formSusun.setData('jenis', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.periodeAwal} error={formSusun.errors.periode_awal}>
                            <input
                                type="date"
                                value={formSusun.data.periode_awal}
                                onChange={(e) => formSusun.setData('periode_awal', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.periodeAkhir} error={formSusun.errors.periode_akhir}>
                            <input
                                type="date"
                                value={formSusun.data.periode_akhir}
                                onChange={(e) => formSusun.setData('periode_akhir', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                    <div className="mt-5 flex justify-end">
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={formSusun.processing}
                            onClick={kirimSusun}
                        >
                            {formSusun.processing ? s.menyimpan : s.susunLaporan}
                        </button>
                    </div>
                </section>

                <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="flex items-center gap-2 font-semibold">
                        <i className="fa-solid fa-user-check text-teal-600" aria-hidden="true" />
                        {s.sinkronPasien}
                    </h2>
                    {pasienTerpilih ? (
                        <div className="mt-4 flex flex-wrap items-center gap-3 rounded-lg border border-teal-200 bg-teal-50/60 px-4 py-3 dark:border-teal-900 dark:bg-teal-950/30">
                            <span className="flex size-10 shrink-0 items-center justify-center rounded-full bg-teal-700 text-xs font-bold text-white">
                                {pasienTerpilih.nama
                                    .split(' ')
                                    .map((w) => w[0])
                                    .filter(Boolean)
                                    .slice(0, 2)
                                    .join('')
                                    .toUpperCase()}
                            </span>
                            <div className="min-w-0 flex-1">
                                <p className="truncate font-medium">{pasienTerpilih.nama}</p>
                                <p className="text-xs text-stone-500">
                                    {pasienTerpilih.no_rm} · NIK {pasienTerpilih.nik || '—'}
                                </p>
                            </div>
                            <button
                                type="button"
                                onClick={() => {
                                    setPasienTerpilih(null);
                                    setKataPasien('');
                                }}
                                className="cursor-pointer text-xs font-medium text-teal-700 hover:text-teal-800 dark:text-teal-300"
                            >
                                {s.ganti}
                            </button>
                        </div>
                    ) : (
                        <>
                            <div className="relative mt-4">
                                <i
                                    className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-base text-stone-400"
                                    aria-hidden="true"
                                />
                                <input
                                    value={kataPasien}
                                    onChange={(e) => setKataPasien(e.target.value)}
                                    placeholder={s.cariPasien}
                                    aria-label={s.cariPasien}
                                    className={inputCls}
                                    style={{ paddingLeft: '2.25rem' }}
                                />
                            </div>
                            <div className="mt-2 max-h-44 overflow-y-auto rounded-md border border-stone-200 dark:border-stone-800">
                                {hasilPasien.map((p) => (
                                    <button
                                        key={p.id}
                                        type="button"
                                        onClick={() => setPasienTerpilih(p)}
                                        className="flex w-full cursor-pointer items-center gap-3 border-b border-stone-100 px-3 py-2 text-left last:border-0 hover:bg-stone-50 dark:border-stone-800 dark:hover:bg-stone-800"
                                    >
                                        <span className="flex size-8 shrink-0 items-center justify-center rounded-full bg-stone-200 text-[10px] font-bold text-stone-700 dark:bg-stone-700 dark:text-stone-200">
                                            {p.nama
                                                .split(' ')
                                                .map((w) => w[0])
                                                .filter(Boolean)
                                                .slice(0, 2)
                                                .join('')
                                                .toUpperCase()}
                                        </span>
                                        <span className="min-w-0 flex-1">
                                            <span className="block truncate text-sm font-medium">{p.nama}</span>
                                            <span className="block text-xs text-stone-500">
                                                {p.no_rm} · NIK {p.nik || '—'}
                                            </span>
                                        </span>
                                    </button>
                                ))}
                                {hasilPasien.length === 0 ? (
                                    <p className="px-3 py-4 text-center text-sm text-stone-500">{s.kosong}</p>
                                ) : null}
                            </div>
                        </>
                    )}
                    <div className="mt-5 flex justify-end">
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={formPasien.processing || !pasienTerpilih}
                            onClick={kirimPasien}
                        >
                            {formPasien.processing ? s.menyimpan : s.sinkronPasien}
                        </button>
                    </div>
                </section>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.sistem}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jenisLaporan}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.periode}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.status}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kodeHttp}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.percobaan}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {antrean.data.map((a) => (
                            <tr key={a.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-medium whitespace-nowrap">{a.sistem}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{a.jenis}</td>
                                <td className="px-4 py-3 whitespace-nowrap">
                                    {a.periode_awal}
                                    {a.periode_akhir ? ` – ${a.periode_akhir}` : ''}
                                </td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span
                                        className={`inline-flex items-center rounded-full px-2.5 py-1 text-xs font-medium ${kelasStatus(a.status_request)}`}
                                    >
                                        {a.status_request}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-center font-mono text-xs">{a.kode_http ?? '—'}</td>
                                <td className="px-4 py-3 text-center">{a.percobaan}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <button
                                        type="button"
                                        className={btnSecondary}
                                        onClick={() =>
                                            router.post(
                                                `/integrasi/satu-sehat/antrean/${a.id}/kirim`,
                                                {},
                                                { preserveScroll: true },
                                            )
                                        }
                                    >
                                        <i className="fa-solid fa-paper-plane" aria-hidden="true" />
                                        {s.kirimLaporan}
                                    </button>
                                </td>
                            </tr>
                        ))}
                        {antrean.data.length === 0 ? (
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
                        {s.halaman} {antrean.current_page} {s.dari} {antrean.last_page}
                    </span>
                    <NomorHalaman
                        aktif={antrean.current_page}
                        total={antrean.last_page}
                        onPilih={(halaman) =>
                            router.get(
                                '/integrasi/satu-sehat',
                                { page: halaman },
                                { preserveScroll: true, preserveState: true },
                            )
                        }
                    />
                </div>
            </section>
        </AppLayout>
    );
}
