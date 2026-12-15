import { router, useForm, usePage } from '@inertiajs/react';

import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface BarisSirs {
    id: number;
    jenis: string;
    periode: string;
    status: string;
    response: string | null;
}

interface Indikator {
    id: number;
    tanggal: string;
    total_bed: number;
    terisi: number;
    masuk: number;
    keluar: number;
    mati: number;
    bor: number | null;
    alos: number | null;
    toi: number | null;
    bto: number | null;
}

interface Props {
    daftar: Paged<BarisSirs>;
    indikatorTerakhir: Indikator | null;
    rl4a: unknown;
    rl4b: unknown;
}

export default function Sirs(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const daftar = props.daftar;
    const ind = props.indikatorTerakhir;

    const formSusun = useForm({ jenis: '', periode: '' });
    const formHitung = useForm({ tanggal: '' });

    const kartuIndikator = ind
        ? [
              ['BOR', ind.bor !== null ? `${ind.bor.toLocaleString()}%` : '—'],
              ['ALOS', ind.alos ?? '—'],
              ['TOI', ind.toi ?? '—'],
              ['BTO', ind.bto ?? '—'],
              ['Total Bed', ind.total_bed],
              ['Terisi', ind.terisi],
              ['Masuk', ind.masuk],
              ['Keluar', ind.keluar],
              ['Mati', ind.mati],
          ]
        : [];

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                <i className="fa-solid fa-chart-line text-teal-600" aria-hidden="true" />
                {s.sirs}
            </h1>

            {ind ? (
                <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="flex items-center gap-2 font-semibold">
                        <i className="fa-solid fa-bed-pulse text-teal-600" aria-hidden="true" />
                        {s.indikatorHunian} · {ind.tanggal}
                    </h2>
                    <div className="mt-4 grid grid-cols-3 gap-3 text-center sm:grid-cols-5 lg:grid-cols-9">
                        {kartuIndikator.map(([label, nilai]) => (
                            <div key={label} className="rounded-lg bg-stone-50 px-2 py-3 dark:bg-stone-800">
                                <p className="text-lg font-bold">{nilai}</p>
                                <p className="text-[11px] tracking-wide text-stone-500 uppercase">{label}</p>
                            </div>
                        ))}
                    </div>
                </section>
            ) : null}

            <div className="mt-4 grid items-start gap-4 lg:grid-cols-2">
                <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="font-semibold">{s.hitungIndikator}</h2>
                    <div className="mt-4 flex flex-wrap items-end gap-3">
                        <Field label={s.tanggal} error={formHitung.errors.tanggal}>
                            <input
                                type="date"
                                value={formHitung.data.tanggal}
                                onChange={(e) => formHitung.setData('tanggal', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <button
                            type="button"
                            className={btnSecondary}
                            disabled={formHitung.processing}
                            onClick={() => {
                                formHitung.transform((d) => ({ tanggal: d.tanggal || undefined }));
                                formHitung.post('/sirs/hitung', { preserveScroll: true });
                            }}
                        >
                            {formHitung.processing ? s.menyimpan : s.hitungIndikator}
                        </button>
                    </div>
                </section>

                <section className="rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="font-semibold">{s.susunLaporanSirs}</h2>
                    <div className="mt-4 grid gap-4 sm:grid-cols-2">
                        <Field label={s.jenis} error={formSusun.errors.jenis}>
                            <input
                                value={formSusun.data.jenis}
                                onChange={(e) => formSusun.setData('jenis', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.periode} error={formSusun.errors.periode}>
                            <input
                                value={formSusun.data.periode}
                                onChange={(e) => formSusun.setData('periode', e.target.value)}
                                placeholder="YYYY-MM"
                                className={inputCls}
                            />
                        </Field>
                    </div>
                    <div className="mt-5 flex justify-end">
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={formSusun.processing}
                            onClick={() =>
                                formSusun.post('/sirs', { preserveScroll: true, onSuccess: () => formSusun.reset() })
                            }
                        >
                            {formSusun.processing ? s.menyimpan : s.susunLaporan}
                        </button>
                    </div>
                </section>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jenis}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.periode}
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
                        {daftar.data.map((l) => (
                            <tr key={l.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-medium whitespace-nowrap">{l.jenis}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{l.periode}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span className="inline-flex items-center rounded-full bg-stone-100 px-2.5 py-1 text-xs font-medium text-stone-700 dark:bg-stone-800 dark:text-stone-200">
                                        {l.status}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <a href={`/sirs/${l.id}/ekspor`} className={`${btnSecondary} mr-2`}>
                                        <i className="fa-solid fa-download" aria-hidden="true" />
                                        {s.unduh}
                                    </a>
                                    <button
                                        type="button"
                                        className={btnSecondary}
                                        onClick={() => router.post(`/sirs/${l.id}/kirim`, {}, { preserveScroll: true })}
                                    >
                                        <i className="fa-solid fa-paper-plane" aria-hidden="true" />
                                        {s.kirimSep}
                                    </button>
                                </td>
                            </tr>
                        ))}
                        {daftar.data.length === 0 ? (
                            <tr>
                                <td colSpan={4} className="px-4 py-10 text-center text-stone-500">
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
                        onPilih={(halaman) =>
                            router.get('/sirs', { page: halaman }, { preserveScroll: true, preserveState: true })
                        }
                    />
                </div>
            </section>
        </AppLayout>
    );
}
