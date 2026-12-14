import { Link, router, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface Opname {
    id: number;
    ruang: string;
    catatan: string | null;
    status: string | null;
    [kunci: string]: unknown;
}

interface BarisOpname {
    id: number;
    stok: number;
    batch: string | null;
    masa_berlaku: string | null;
    kode_barang: string;
    nama_barang: string;
}

interface Props {
    opname: Opname;
    barang: BarisOpname[];
}

export default function DetailOpname(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [qtyHasil, setQtyHasil] = useState<Record<number, string>>({});
    const [batalTerbuka, setBatalTerbuka] = useState(false);
    const formBatal = useForm({ alasan: '' });
    const [mengirim, setMengirim] = useState(false);

    const finalkan = () => {
        setMengirim(true);
        router.post(
            `/gudang/opname/${props.opname.id}/final`,
            {
                hasil: props.barang.map((b) => ({
                    gudang_stok_id: b.id,
                    qty_hasil: Number(qtyHasil[b.id] ?? b.stok),
                })),
            },
            { preserveScroll: true, onFinish: () => setMengirim(false) },
        );
    };

    const batalkan = () => {
        formBatal.post(`/gudang/opname/${props.opname.id}/batal`, {
            preserveScroll: true,
            onSuccess: () => setBatalTerbuka(false),
        });
    };

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">
                        {s.stokOpname} #{props.opname.id}
                    </h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {s.ruangan}: {props.opname.ruang}
                        {props.opname.status ? ` · ${props.opname.status}` : ''}
                    </p>
                </div>
                <div className="flex gap-2">
                    <Link
                        href="/gudang/opname"
                        className="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-stone-300 bg-white px-3.5 py-2 text-sm font-medium text-stone-700 shadow-sm transition-colors hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                    >
                        <i className="fa-solid fa-arrow-left" aria-hidden="true" />
                        {s.kembali}
                    </Link>
                    <button
                        type="button"
                        className="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-red-200 bg-red-50 px-3.5 py-2 text-sm font-medium text-red-700 shadow-sm transition-colors hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300"
                        onClick={() => setBatalTerbuka(true)}
                    >
                        <i className="fa-solid fa-ban" aria-hidden="true" />
                        {s.batalOpname}
                    </button>
                    <button type="button" className={btnPrimary} disabled={mengirim} onClick={finalkan}>
                        <i className="fa-solid fa-flag-checkered" aria-hidden="true" />
                        {mengirim ? s.menyimpan : s.finalOpname}
                    </button>
                </div>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.barang}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                Batch
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kadaluarsa}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.qtySistem}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.qtyHasil}
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {props.barang.map((b) => (
                            <tr key={b.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 whitespace-nowrap">
                                    <p className="font-medium">{b.nama_barang}</p>
                                    <p className="font-mono text-xs text-stone-500">{b.kode_barang}</p>
                                </td>
                                <td className="px-4 py-3 whitespace-nowrap">{b.batch ?? '—'}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{b.masa_berlaku ?? '—'}</td>
                                <td className="px-4 py-3 text-right font-medium">{b.stok}</td>
                                <td className="px-4 py-3 text-right">
                                    <input
                                        type="number"
                                        min={0}
                                        step="any"
                                        value={qtyHasil[b.id] ?? String(b.stok)}
                                        aria-label={`${s.qtyHasil} ${b.nama_barang}`}
                                        onChange={(e) => setQtyHasil((lama) => ({ ...lama, [b.id]: e.target.value }))}
                                        className={`${inputCls} ml-auto w-28 text-right`}
                                    />
                                </td>
                            </tr>
                        ))}
                        {props.barang.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>

            {batalTerbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setBatalTerbuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.batalOpname}
                        className="w-full max-w-md overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.batalOpname}</h2>
                            <button
                                type="button"
                                onClick={() => setBatalTerbuka(false)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="px-5 py-4">
                            <Field label={s.alasan} error={formBatal.errors.alasan}>
                                <textarea
                                    rows={3}
                                    value={formBatal.data.alasan}
                                    onChange={(e) => formBatal.setData('alasan', e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button
                                type="button"
                                className="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-red-200 bg-red-50 px-3.5 py-2 text-sm font-medium text-red-700 shadow-sm transition-colors hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300"
                                disabled={formBatal.processing}
                                onClick={() => {
                                    setBatalTerbuka(false);
                                    batalkan();
                                }}
                            >
                                {s.batalOpname}
                            </button>
                            <button type="button" className={btnSecondary} onClick={() => setBatalTerbuka(false)}>
                                {s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}
