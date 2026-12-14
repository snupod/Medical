import { router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface BarisGrouping {
    id: number;
    pendaftaran_id: number;
    nomor_tagihan: string | null;
    inacbg: string;
    regional: string;
    kelas_rawat: number;
    jenis_pelayanan: number;
    tarif_inacbg: number;
    total_tagihan: number;
    sisa_pasien: number;
    status: string;
}

interface TagihanPilihan {
    id: number;
    nomor: string;
    total: number;
}

interface Props {
    groupings: Paged<BarisGrouping>;
    tagihans: TagihanPilihan[];
}

export default function Grouping(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const locale = tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';
    const groupings = props.groupings;

    const form = useForm({
        pembayaran_tagihan_id: '',
        inacbg: '',
        kelas_rawat: '1',
        jenis_pelayanan: '1',
        regional: '',
    });

    const formKatalog = useForm({ isi_csv: '', beri_sisa: false });

    const [galatFile, setGalatFile] = useState('');

    const rupiah = (n: number) => n.toLocaleString(locale);

    const kirimGrouping = () => {
        form.transform((data) => ({
            ...data,
            pembayaran_tagihan_id: Number(data.pembayaran_tagihan_id),
            kelas_rawat: Number(data.kelas_rawat),
            jenis_pelayanan: Number(data.jenis_pelayanan),
            regional: data.regional || undefined,
        }));
        form.post('/inacbg/grouping', {
            preserveScroll: true,
            onSuccess: () => form.reset(),
        });
    };

    const kirimKatalog = () => {
        if (!formKatalog.data.isi_csv.trim()) {
            setGalatFile(s.lengkapiField);
            return;
        }
        formKatalog.post('/inacbg/katalog', {
            preserveScroll: true,
            onSuccess: () => formKatalog.reset(),
        });
    };

    const bacaBerkas = async (berkas: File | undefined) => {
        if (!berkas) return;
        setGalatFile('');
        try {
            const teks = await berkas.text();
            formKatalog.setData('isi_csv', teks);
        } catch {
            setGalatFile(s.galatMuat);
        }
    };

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                <i className="fa-solid fa-layer-group text-teal-600" aria-hidden="true" />
                {s.groupingInacbg}
            </h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="font-semibold">{s.groupingInacbg}</h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
                    <div className="sm:col-span-2">
                        <Field label={s.nomorTagihan} error={form.errors.pembayaran_tagihan_id}>
                            <select
                                value={form.data.pembayaran_tagihan_id}
                                onChange={(e) => form.setData('pembayaran_tagihan_id', e.target.value)}
                                className={inputCls}
                            >
                                <option value="">—</option>
                                {props.tagihans.map((t) => (
                                    <option key={t.id} value={t.id}>
                                        {t.nomor} · {rupiah(t.total)}
                                    </option>
                                ))}
                            </select>
                        </Field>
                    </div>
                    <Field label={s.kodeInacbg} error={form.errors.inacbg}>
                        <input
                            value={form.data.inacbg}
                            onChange={(e) => form.setData('inacbg', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.kelasRawat} error={form.errors.kelas_rawat}>
                        <select
                            value={form.data.kelas_rawat}
                            onChange={(e) => form.setData('kelas_rawat', e.target.value)}
                            className={inputCls}
                        >
                            <option value="1">1</option>
                            <option value="2">2</option>
                            <option value="3">3</option>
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
                    <Field label="Regional" error={form.errors.regional}>
                        <input
                            value={form.data.regional}
                            onChange={(e) => form.setData('regional', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                </div>
                <div className="mt-5 flex justify-end">
                    <button type="button" className={btnPrimary} disabled={form.processing} onClick={kirimGrouping}>
                        {form.processing ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </section>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="flex items-center gap-2 font-semibold">
                    <i className="fa-solid fa-file-csv text-teal-600" aria-hidden="true" />
                    {s.imporKatalog}
                </h2>
                <div className="mt-4 grid gap-4">
                    <Field label={s.isiCsv} error={formKatalog.errors.isi_csv}>
                        <textarea
                            rows={5}
                            value={formKatalog.data.isi_csv}
                            onChange={(e) => formKatalog.setData('isi_csv', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <div className="flex flex-wrap items-center gap-3">
                        <input
                            type="file"
                            accept=".csv,text/csv,text/plain"
                            aria-label={s.imporKatalog}
                            className="text-sm"
                            onChange={(e) => void bacaBerkas(e.target.files?.[0])}
                        />
                        <label className="flex cursor-pointer items-center gap-2 text-sm font-medium">
                            <input
                                type="checkbox"
                                checked={formKatalog.data.beri_sisa}
                                onChange={(e) => formKatalog.setData('beri_sisa', e.target.checked)}
                                className="size-4 accent-teal-600"
                            />
                            {s.beriSisa}
                        </label>
                    </div>
                    {galatFile ? (
                        <p className="rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
                            {galatFile}
                        </p>
                    ) : null}
                    <div className="flex justify-end">
                        <button
                            type="button"
                            className={btnSecondary}
                            disabled={formKatalog.processing}
                            onClick={kirimKatalog}
                        >
                            {formKatalog.processing ? s.menyimpan : s.imporKatalog}
                        </button>
                    </div>
                </div>
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.nomorTagihan}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kodeInacbg}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kelasRawat}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.jenisPelayanan}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tarifInacbg}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.totalTagihan}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.sisaPasien}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.status}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {groupings.data.map((g) => (
                            <tr key={g.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">
                                    {g.nomor_tagihan ?? '—'}
                                </td>
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{g.inacbg}</td>
                                <td className="px-4 py-3 text-center">{g.kelas_rawat}</td>
                                <td className="px-4 py-3 text-center">
                                    {g.jenis_pelayanan === 1 ? s.rawatInap : s.rawatJalan}
                                </td>
                                <td className="px-4 py-3 text-right font-mono text-xs whitespace-nowrap">
                                    {rupiah(g.tarif_inacbg)}
                                </td>
                                <td className="px-4 py-3 text-right font-mono text-xs whitespace-nowrap">
                                    {rupiah(g.total_tagihan)}
                                </td>
                                <td className="px-4 py-3 text-right font-mono text-xs whitespace-nowrap">
                                    {rupiah(g.sisa_pasien)}
                                </td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span className="inline-flex items-center rounded-full bg-stone-100 px-2.5 py-1 text-xs font-medium text-stone-700 dark:bg-stone-800 dark:text-stone-200">
                                        {g.status}
                                    </span>
                                </td>
                            </tr>
                        ))}
                        {groupings.data.length === 0 ? (
                            <tr>
                                <td colSpan={8} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {s.halaman} {groupings.current_page} {s.dari} {groupings.last_page}
                    </span>
                    <NomorHalaman
                        aktif={groupings.current_page}
                        total={groupings.last_page}
                        onPilih={(halaman) =>
                            router.get(
                                '/inacbg/grouping',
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
