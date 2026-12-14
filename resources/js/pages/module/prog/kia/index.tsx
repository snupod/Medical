import { router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { ambilJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface BarisKia {
    id: number;
    pasien_id: number;
    no_rm: string;
    nama_ibu: string;
    hpht: string | null;
    hpl: string | null;
    status: string | null;
    risiko: string | null;
    kunjungans_count: number;
}

interface PasienPilihan {
    id: number;
    nama: string;
    no_rm: string;
    nik: string | null;
    no_bpjs: string | null;
}

interface Props {
    daftar: BarisKia[];
    filter: { status?: string | null };
}

export default function Kia(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [statusFilter, setStatusFilter] = useState(props.filter.status ?? '');
    const [kata, setKata] = useState('');
    const [hasil, setHasil] = useState<PasienPilihan[]>([]);
    const [pasien, setPasien] = useState<PasienPilihan | null>(null);
    const timer = useRef<number | null>(null);

    const formIbu = useForm({ pasien_id: '', nama_ibu: '', hpht: '', hpl: '', status: 'aktif', risiko: '' });
    const [kiaId, setKiaId] = useState<number | null>(null);
    const formKunjungan = useForm({
        tanggal: '',
        jenis: 'ANC',
        bb: '',
        tb: '',
        tensi: '',
        djj: '',
        keluhan: '',
        tindakan: '',
    });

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

    const pilihPasien = (p: PasienPilihan) => {
        setPasien(p);
        formIbu.setData((lama) => ({ ...lama, pasien_id: String(p.id), nama_ibu: p.nama }));
    };

    const kirimIbu = () => {
        formIbu.transform((d) => ({
            ...d,
            hpht: d.hpht || undefined,
            hpl: d.hpl || undefined,
            risiko: d.risiko || undefined,
        }));
        formIbu.post('/prog/kia', {
            preserveScroll: true,
            onSuccess: () => {
                setPasien(null);
                setKata('');
                formIbu.reset();
            },
        });
    };

    const kirimKunjungan = () => {
        if (kiaId === null) return;
        formKunjungan.transform((d) => ({
            ...d,
            bb: d.bb === '' ? undefined : Number(d.bb),
            tb: d.tb === '' ? undefined : Number(d.tb),
            djj: d.djj === '' ? undefined : Number(d.djj),
            tensi: d.tensi || undefined,
            keluhan: d.keluhan || undefined,
            tindakan: d.tindakan || undefined,
        }));
        formKunjungan.post(`/prog/kia/${kiaId}/kunjungan`, {
            preserveScroll: true,
            onSuccess: () => setKiaId(null),
        });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.registerKia}</h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="flex items-center gap-2 font-semibold">
                    <i className="fa-solid fa-user-plus text-teal-600" aria-hidden="true" />
                    {s.daftarIbu}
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
                                formIbu.setData('pasien_id', '');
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
                                    onClick={() => pilihPasien(p)}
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
                <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
                    <Field label={s.nama} error={formIbu.errors.nama_ibu}>
                        <input
                            value={formIbu.data.nama_ibu}
                            onChange={(e) => formIbu.setData('nama_ibu', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.hpht} error={formIbu.errors.hpht}>
                        <input
                            type="date"
                            value={formIbu.data.hpht}
                            onChange={(e) => formIbu.setData('hpht', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.hpl} error={formIbu.errors.hpl}>
                        <input
                            type="date"
                            value={formIbu.data.hpl}
                            onChange={(e) => formIbu.setData('hpl', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.status} error={formIbu.errors.status}>
                        <input
                            value={formIbu.data.status}
                            onChange={(e) => formIbu.setData('status', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.risiko} error={formIbu.errors.risiko}>
                        <input
                            value={formIbu.data.risiko}
                            onChange={(e) => formIbu.setData('risiko', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                </div>
                <div className="mt-5 flex justify-end">
                    <button
                        type="button"
                        className={btnPrimary}
                        disabled={formIbu.processing || !pasien}
                        onClick={kirimIbu}
                    >
                        {formIbu.processing ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <h2 className="text-sm font-semibold">
                        {props.daftar.length} {s.registerKia}
                    </h2>
                    <select
                        value={statusFilter}
                        aria-label={s.status}
                        onChange={(e) => {
                            setStatusFilter(e.target.value);
                            router.get('/prog/kia', e.target.value ? { status: e.target.value } : {}, {
                                preserveScroll: true,
                                preserveState: true,
                            });
                        }}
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
                                {s.nomorRm}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nama}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.hpl}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kunjunganKia}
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
                                <td className="px-4 py-3 font-mono text-xs">{d.no_rm}</td>
                                <td className="px-4 py-3 font-medium whitespace-nowrap">{d.nama_ibu}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{d.hpl ?? '—'}</td>
                                <td className="px-4 py-3 text-center">{d.kunjungans_count}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">{d.status ?? '—'}</td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <button
                                        type="button"
                                        className={btnSecondary}
                                        onClick={() => {
                                            setKiaId(d.id);
                                            formKunjungan.clearErrors();
                                        }}
                                    >
                                        <i className="fa-solid fa-stethoscope" aria-hidden="true" />
                                        {s.kunjunganKia}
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

            {kiaId !== null ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setKiaId(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.kunjunganKia}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-lg flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.kunjunganKia}</h2>
                            <button
                                type="button"
                                onClick={() => setKiaId(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label={s.tanggal} error={formKunjungan.errors.tanggal}>
                                    <input
                                        type="date"
                                        value={formKunjungan.data.tanggal}
                                        onChange={(e) => formKunjungan.setData('tanggal', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.jenis} error={formKunjungan.errors.jenis}>
                                    <select
                                        value={formKunjungan.data.jenis}
                                        onChange={(e) => formKunjungan.setData('jenis', e.target.value)}
                                        className={inputCls}
                                    >
                                        <option value="ANC">ANC</option>
                                        <option value="PNC">PNC</option>
                                        <option value="bayi">Bayi</option>
                                        <option value="balita">Balita</option>
                                    </select>
                                </Field>
                                <Field label="BB (kg)" error={formKunjungan.errors.bb}>
                                    <input
                                        type="number"
                                        step="any"
                                        value={formKunjungan.data.bb}
                                        onChange={(e) => formKunjungan.setData('bb', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label="TB (cm)" error={formKunjungan.errors.tb}>
                                    <input
                                        type="number"
                                        step="any"
                                        value={formKunjungan.data.tb}
                                        onChange={(e) => formKunjungan.setData('tb', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label="Tensi" error={formKunjungan.errors.tensi}>
                                    <input
                                        value={formKunjungan.data.tensi}
                                        onChange={(e) => formKunjungan.setData('tensi', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label="DJJ" error={formKunjungan.errors.djj}>
                                    <input
                                        type="number"
                                        value={formKunjungan.data.djj}
                                        onChange={(e) => formKunjungan.setData('djj', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.keluhan} error={formKunjungan.errors.keluhan}>
                                    <input
                                        value={formKunjungan.data.keluhan}
                                        onChange={(e) => formKunjungan.setData('keluhan', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.tindakan} error={formKunjungan.errors.tindakan}>
                                    <input
                                        value={formKunjungan.data.tindakan}
                                        onChange={(e) => formKunjungan.setData('tindakan', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                            </div>
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button
                                type="button"
                                className={btnPrimary}
                                disabled={formKunjungan.processing}
                                onClick={kirimKunjungan}
                            >
                                {formKunjungan.processing ? s.menyimpan : s.simpan}
                            </button>
                            <button type="button" className={btnSecondary} onClick={() => setKiaId(null)}>
                                {s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}
