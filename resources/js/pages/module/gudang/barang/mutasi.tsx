import { Link, router, usePage } from '@inertiajs/react';

import { kamus } from '../../../../bahasa';
import { Flash, NomorHalaman } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface BarangRingkas {
    id: number;
    kode: string;
    nama: string;
    kategori: string | null;
    satuan: string | null;
}

interface Mutasi {
    id: number;
    gudang_stok_id: number;
    gudang_barang_id: number;
    tipe: string;
    qty: number;
    qty_sebelum: number;
    qty_sesudah: number;
    referensi_tipe: string | null;
    referensi_id: number | null;
    catatan: string | null;
    created_at: string | null;
}

interface Props {
    barang: BarangRingkas;
    mutasi: Paged<Mutasi>;
}

export default function MutasiBarang(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const mutasi = props.mutasi;

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">
                        {s.mutasiStok} — {props.barang.nama}
                    </h1>
                    <p className="mt-1 font-mono text-sm text-stone-500">{props.barang.kode}</p>
                </div>
                <Link
                    href="/gudang/barang"
                    className="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-stone-300 bg-white px-3.5 py-2 text-sm font-medium text-stone-700 shadow-sm transition-colors hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                >
                    <i className="fa-solid fa-arrow-left" aria-hidden="true" />
                    {s.kembali}
                </Link>
            </div>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.waktu}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tipe}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                Qty
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.qtySebelum}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.qtySesudah}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.catatan}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {mutasi.data.map((m) => (
                            <tr key={m.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">{m.created_at ?? '—'}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{m.tipe}</td>
                                <td className="px-4 py-3 text-right font-medium">{m.qty}</td>
                                <td className="px-4 py-3 text-right">{m.qty_sebelum}</td>
                                <td className="px-4 py-3 text-right">{m.qty_sesudah}</td>
                                <td className="px-4 py-3">{m.catatan ?? '—'}</td>
                            </tr>
                        ))}
                        {mutasi.data.length === 0 ? (
                            <tr>
                                <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
                <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                    <span>
                        {s.halaman} {mutasi.current_page} {s.dari} {mutasi.last_page}
                    </span>
                    <NomorHalaman
                        aktif={mutasi.current_page}
                        total={mutasi.last_page}
                        onPilih={(halaman) =>
                            router.get(
                                `/gudang/barang/${props.barang.id}/mutasi`,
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
