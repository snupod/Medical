import { useForm, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { ambilJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface Riwayat {
    id: number;
    pasien_id: number;
    nama_pasien: string | null;
    no_rm: string | null;
    jadwal_id: number | null;
    vaksin: string;
    dosis_ke: number;
    tanggal: string;
    usia_bulan: number | null;
    merk: string | null;
    no_batch: string | null;
    tempat: string | null;
    petugas: string | null;
}

interface Jadwal {
    id: number;
    vaksin: string;
    dosis_ke: number;
    usia_bulan_min: number;
    combo_grup: string | null;
    keterangan: string | null;
}

interface PetugasPilihan {
    id: number;
    nama: string;
}

interface PasienPilihan {
    id: number;
    nama: string;
    no_rm: string;
    nik: string | null;
    no_bpjs: string | null;
}

interface Props {
    riwayat: Riwayat[];
    jadwals: Jadwal[];
    petugas: PetugasPilihan[];
}

export default function Imunisasi(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [kata, setKata] = useState('');
    const [hasil, setHasil] = useState<PasienPilihan[]>([]);
    const [pasien, setPasien] = useState<PasienPilihan | null>(null);
    const timer = useRef<number | null>(null);

    const formRiwayat = useForm({
        pasien_id: '',
        jadwal_id: '',
        vaksin: '',
        dosis_ke: '1',
        tanggal: '',
        usia_bulan: '',
        merk: '',
        no_batch: '',
        tempat: '',
        petugas: '',
    });
    const formJadwal = useForm({ vaksin: '', dosis_ke: '1', usia_bulan_min: '0', combo_grup: '', keterangan: '' });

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

    const kirimRiwayat = () => {
        formRiwayat.transform((d) => ({
            ...d,
            pasien_id: Number(d.pasien_id),
            jadwal_id: d.jadwal_id === '' ? undefined : Number(d.jadwal_id),
            dosis_ke: Number(d.dosis_ke),
            usia_bulan: d.usia_bulan === '' ? undefined : Number(d.usia_bulan),
            merk: d.merk || undefined,
            no_batch: d.no_batch || undefined,
            tempat: d.tempat || undefined,
            petugas: d.petugas || undefined,
        }));
        formRiwayat.post('/prog/imunisasi', {
            preserveScroll: true,
            onSuccess: () => {
                setPasien(null);
                setKata('');
                formRiwayat.reset();
            },
        });
    };

    const kirimJadwal = () => {
        formJadwal.transform((d) => ({
            ...d,
            dosis_ke: Number(d.dosis_ke),
            usia_bulan_min: Number(d.usia_bulan_min),
            combo_grup: d.combo_grup || undefined,
            keterangan: d.keterangan || undefined,
        }));
        formJadwal.post('/prog/imunisasi/jadwal', { preserveScroll: true, onSuccess: () => formJadwal.reset() });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.imunisasi}</h1>

            <div className="mt-4 grid items-start gap-4 lg:grid-cols-2">
                <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="flex items-center gap-2 font-semibold">
                        <i className="fa-solid fa-syringe text-teal-600" aria-hidden="true" />
                        {s.riwayatImunisasi}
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
                                    formRiwayat.setData('pasien_id', '');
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
                                    value={kata}
                                    onChange={(e) => setKata(e.target.value)}
                                    placeholder={s.cariPasien}
                                    aria-label={s.cariPasien}
                                    className={inputCls}
                                    style={{ paddingLeft: '2.25rem' }}
                                />
                            </div>
                            <div className="mt-2 rounded-md border border-stone-200 dark:border-stone-800">
                                {hasil.map((p) => (
                                    <button
                                        key={p.id}
                                        type="button"
                                        onClick={() => {
                                            setPasien(p);
                                            formRiwayat.setData('pasien_id', String(p.id));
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
                    <div className="mt-4 grid gap-4 sm:grid-cols-2">
                        <Field label={s.jadwalImunisasi} error={formRiwayat.errors.jadwal_id}>
                            <select
                                value={formRiwayat.data.jadwal_id}
                                onChange={(e) => formRiwayat.setData('jadwal_id', e.target.value)}
                                className={inputCls}
                            >
                                <option value="">—</option>
                                {props.jadwals.map((j) => (
                                    <option key={j.id} value={j.id}>
                                        {j.vaksin} · {s.dosisKe} {j.dosis_ke}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.vaksin} error={formRiwayat.errors.vaksin}>
                            <input
                                value={formRiwayat.data.vaksin}
                                onChange={(e) => formRiwayat.setData('vaksin', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.dosisKe} error={formRiwayat.errors.dosis_ke}>
                            <input
                                type="number"
                                min={0}
                                value={formRiwayat.data.dosis_ke}
                                onChange={(e) => formRiwayat.setData('dosis_ke', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.tanggal} error={formRiwayat.errors.tanggal}>
                            <input
                                type="date"
                                value={formRiwayat.data.tanggal}
                                onChange={(e) => formRiwayat.setData('tanggal', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.usiaBulan} error={formRiwayat.errors.usia_bulan}>
                            <input
                                type="number"
                                min={0}
                                value={formRiwayat.data.usia_bulan}
                                onChange={(e) => formRiwayat.setData('usia_bulan', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.merk} error={formRiwayat.errors.merk}>
                            <input
                                value={formRiwayat.data.merk}
                                onChange={(e) => formRiwayat.setData('merk', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.noBatch} error={formRiwayat.errors.no_batch}>
                            <input
                                value={formRiwayat.data.no_batch}
                                onChange={(e) => formRiwayat.setData('no_batch', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.tempat} error={formRiwayat.errors.tempat}>
                            <input
                                value={formRiwayat.data.tempat}
                                onChange={(e) => formRiwayat.setData('tempat', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.petugas} error={formRiwayat.errors.petugas}>
                            <select
                                value={formRiwayat.data.petugas}
                                onChange={(e) => formRiwayat.setData('petugas', e.target.value)}
                                className={inputCls}
                            >
                                <option value="">—</option>
                                {props.petugas.map((p) => (
                                    <option key={p.id} value={p.nama}>
                                        {p.nama}
                                    </option>
                                ))}
                            </select>
                        </Field>
                    </div>
                    <div className="mt-5 flex justify-end">
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={formRiwayat.processing || !pasien}
                            onClick={kirimRiwayat}
                        >
                            {formRiwayat.processing ? s.menyimpan : s.simpan}
                        </button>
                    </div>
                </section>

                <div className="space-y-4">
                    <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <h2 className="flex items-center gap-2 font-semibold">
                            <i className="fa-solid fa-calendar-plus text-teal-600" aria-hidden="true" />
                            {s.jadwalImunisasi}
                        </h2>
                        <div className="mt-4 grid gap-4 sm:grid-cols-2">
                            <Field label={s.vaksin} error={formJadwal.errors.vaksin}>
                                <input
                                    value={formJadwal.data.vaksin}
                                    onChange={(e) => formJadwal.setData('vaksin', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.dosisKe} error={formJadwal.errors.dosis_ke}>
                                <input
                                    type="number"
                                    min={0}
                                    value={formJadwal.data.dosis_ke}
                                    onChange={(e) => formJadwal.setData('dosis_ke', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.usiaBulanMin} error={formJadwal.errors.usia_bulan_min}>
                                <input
                                    type="number"
                                    min={0}
                                    value={formJadwal.data.usia_bulan_min}
                                    onChange={(e) => formJadwal.setData('usia_bulan_min', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label="Combo Grup" error={formJadwal.errors.combo_grup}>
                                <input
                                    value={formJadwal.data.combo_grup}
                                    onChange={(e) => formJadwal.setData('combo_grup', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <div className="sm:col-span-2">
                                <Field label={s.keterangan} error={formJadwal.errors.keterangan}>
                                    <input
                                        value={formJadwal.data.keterangan}
                                        onChange={(e) => formJadwal.setData('keterangan', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                            </div>
                        </div>
                        <div className="mt-5 flex justify-end">
                            <button
                                type="button"
                                className={btnSecondary}
                                disabled={formJadwal.processing}
                                onClick={kirimJadwal}
                            >
                                {formJadwal.processing ? s.menyimpan : s.simpan}
                            </button>
                        </div>
                    </section>

                    <section className="overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                        {s.vaksin}
                                    </th>
                                    <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                        {s.dosisKe}
                                    </th>
                                    <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                        {s.usiaBulanMin}
                                    </th>
                                </tr>
                            </thead>
                            <tbody>
                                {props.jadwals.map((j) => (
                                    <tr
                                        key={j.id}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-4 py-3 whitespace-nowrap">{j.vaksin}</td>
                                        <td className="px-4 py-3 text-center">{j.dosis_ke}</td>
                                        <td className="px-4 py-3 text-center">{j.usia_bulan_min}</td>
                                    </tr>
                                ))}
                                {props.jadwals.length === 0 ? (
                                    <tr>
                                        <td colSpan={3} className="px-4 py-8 text-center text-stone-500">
                                            {s.kosong}
                                        </td>
                                    </tr>
                                ) : null}
                            </tbody>
                        </table>
                    </section>
                </div>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <h2 className="text-sm font-semibold">{s.riwayatImunisasi}</h2>
                </div>
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.pasien}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.vaksin}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.dosisKe}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tanggal}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.petugas}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.riwayat.map((r) => (
                            <tr key={r.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 whitespace-nowrap">
                                    <p className="font-medium">{r.nama_pasien ?? '—'}</p>
                                    <p className="font-mono text-xs text-stone-500">{r.no_rm ?? ''}</p>
                                </td>
                                <td className="px-4 py-3 whitespace-nowrap">{r.vaksin}</td>
                                <td className="px-4 py-3 text-center">{r.dosis_ke}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{r.tanggal}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{r.petugas ?? '—'}</td>
                            </tr>
                        ))}
                        {props.riwayat.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>
        </AppLayout>
    );
}
