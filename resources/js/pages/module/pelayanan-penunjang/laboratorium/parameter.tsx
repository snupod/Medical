import { usePage } from '@inertiajs/react';

import { kamus } from '../../../../bahasa';
import { Flash } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface BarisRentang {
    id: number;
    jenis_kelamin: string | null;
    usia_min_bulan: number | null;
    usia_max_bulan: number | null;
    nilai_min: number | null;
    nilai_max: number | null;
    aktif: boolean;
    terverifikasi: boolean;
}

interface BarisParameter {
    id: number;
    kode: string;
    nama: string;
    satuan: string | null;
    loinc: string | null;
    metode: string | null;
    numerik: boolean;
    aktif: boolean;
    urutan: number;
    rentangs: BarisRentang[];
}

interface Props {
    parameters: BarisParameter[];
}

export default function LaboratoriumParameter(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />
            <div>
                <h1 className="mt-2 text-2xl font-bold">{s.parameter}</h1>
                <p className="mt-1 text-sm text-stone-500">
                    {s.jumlahData.replace('{n}', String(props.parameters.length))}
                </p>
            </div>
            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[12%]" />
                        <col className="w-[24%]" />
                        <col className="w-[10%]" />
                        <col className="w-[14%]" />
                        <col className="w-[10%]" />
                        <col className="w-[30%]" />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.kode}</th>
                            <th className={th}>{s.nama}</th>
                            <th className={th}>{s.satuan}</th>
                            <th className={th}>{s.metode}</th>
                            <th className={th}>{s.aktif}</th>
                            <th className={th}>{s.rentangRujukan}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.parameters.map((p) => (
                            <tr
                                key={p.id}
                                className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-3 py-3 font-mono text-xs break-all">{p.kode}</td>
                                <td className="px-3 py-3 break-words">{p.nama}</td>
                                <td className="px-3 py-3">{p.satuan || '—'}</td>
                                <td className="px-3 py-3 break-words">{p.metode || p.loinc || '—'}</td>
                                <td className="px-3 py-3">{p.aktif ? s.ya : s.tidakBerlaku}</td>
                                <td className="px-3 py-3 text-xs break-words text-stone-600 dark:text-stone-300">
                                    {p.rentangs.length === 0
                                        ? '—'
                                        : p.rentangs
                                              .map(
                                                  (r) =>
                                                      `${r.jenis_kelamin ?? '*'}: ${r.nilai_min ?? '–'}–${r.nilai_max ?? '–'}${r.terverifikasi ? ' ✓' : ''}`,
                                              )
                                              .join(' · ')}
                                </td>
                            </tr>
                        ))}
                        {props.parameters.length === 0 ? (
                            <tr>
                                <td colSpan={6} className="px-4 py-10 text-center text-stone-500">
                                    {s.belumAdaData}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>
        </AppLayout>
    );
}
