import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface BarisBerkas {
    id: number;
    tahun: number;
    bulan: number;
    jenis_pelayanan: number;
    status: string;
    jumlah_sep: number;
    dikirim_pada: string | null;
}

interface Props {
    berkas: Paged<BarisBerkas>;
}

export default function BerkasKlaim(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const berkas = props.berkas;

    const sekarang = new Date();
    const form = useForm({
        tahun: String(sekarang.getFullYear()),
        bulan: String(sekarang.getMonth() + 1),
        jenis_pelayanan: '1',
    });
    const [memprosesId, setMemprosesId] = useState<number | null>(null);

    const labelBulan = (bulan: number) =>
        new Date(2026, bulan - 1, 1).toLocaleDateString(tampilan.bahasa === 'en' ? 'en-US' : 'id-ID', {
            month: 'long',
        });

    const kelasStatus = (status: string) =>
        status === 'diterima'
            ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
            : status === 'dikirim'
              ? 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200'
              : 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200';

    const labelStatus = (status: string) =>
        status === 'diterima' ? s.diterima : status === 'dikirim' ? s.dikirim : s.terbuka;

    const kirimAksi = (id: number, aksi: 'dikirim' | 'diterima') => {
        setMemprosesId(id);
        router.post(`/berkas-klaim/${id}/${aksi}`, {}, { preserveScroll: true, onFinish: () => setMemprosesId(null) });
    };

    const kirimHimpun = () => {
        form.transform((data) => ({
            ...data,
            tahun: Number(data.tahun),
            bulan: Number(data.bulan),
            jenis_pelayanan: Number(data.jenis_pelayanan),
        }));
        form.post('/berkas-klaim/himpun', { preserveScroll: true });
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                <i className="fa-solid fa-folder-open text-teal-600" aria-hidden="true" />
                {s.berkasKlaim}
            </h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="font-semibold">{s.himpunBerkas}</h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <Field label={s.tahun} error={form.errors.tahun}>
                        <input
                            type="number"
                            min={2000}
                            max={2100}
                            value={form.data.tahun}
                            onChange={(e) => form.setData('tahun', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.bulanLabel} error={form.errors.bulan}>
                        <select
                            value={form.data.bulan}
                            onChange={(e) => form.setData('bulan', e.target.value)}
                            className={inputCls}
                        >
                            {Array.from({ length: 12 }, (_, i) => (
                                <option key={i + 1} value={i + 1}>
                                    {labelBulan(i + 1)}
                                </option>
                            ))}
                        </select>
                    </Field>
                    <Field label={s.jenisPelayanan} error={form.errors.jenis_pelayanan}>
                        <select
                            value={form.data.jenis_pelayanan}
                            onChange={(e) => form.setData('jenis_pelayanan', e.target.value)}
                            className={inputCls}
                        >
                            <option value="1">{s.rawatInap}</option>
                            <option value="2">{s.rawatJalan}</option>
                        </select>
                    </Field>
                    <div className="flex items-end">
                        <button type="button" className={btnPrimary} disabled={form.processing} onClick={kirimHimpun}>
                            {form.processing ? s.menyimpan : s.himpunBerkas}
                        </button>
                    </div>
                </div>
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.periode}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jenisPelayanan}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jumlahSep}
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
                        {berkas.data.map((b) => (
                            <tr key={b.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-medium whitespace-nowrap">
                                    {labelBulan(b.bulan)} {b.tahun}
                                </td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    {b.jenis_pelayanan === 1 ? s.rawatInap : s.rawatJalan}
                                </td>
                                <td className="px-4 py-3 text-center">{b.jumlah_sep}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span
                                        className={`inline-flex items-center rounded-full px-2.5 py-1 text-xs font-medium ${kelasStatus(b.status)}`}
                                    >
                                        {labelStatus(b.status)}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <div className="flex justify-end gap-1.5">
                                        {b.status === 'terbuka' ? (
                                            <button
                                                type="button"
                                                className={btnSecondary}
                                                disabled={memprosesId === b.id}
                                                onClick={() => kirimAksi(b.id, 'dikirim')}
                                            >
                                                <i className="fa-solid fa-paper-plane" aria-hidden="true" />
                                                {s.tandaiDikirim}
                                            </button>
                                        ) : null}
                                        {b.status === 'dikirim' ? (
                                            <button
                                                type="button"
                                                className={btnSecondary}
                                                disabled={memprosesId === b.id}
                                                onClick={() => kirimAksi(b.id, 'diterima')}
                                            >
                                                <i className="fa-solid fa-check" aria-hidden="true" />
                                                {s.tandaiDiterima}
                                            </button>
                                        ) : null}
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {berkas.data.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {s.halaman} {berkas.current_page} {s.dari} {berkas.last_page}
                    </span>
                    <NomorHalaman
                        aktif={berkas.current_page}
                        total={berkas.last_page}
                        onPilih={(halaman) =>
                            router.get(
                                '/berkas-klaim',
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
