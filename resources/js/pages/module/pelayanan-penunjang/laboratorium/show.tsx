import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface ParameterRingkas {
    id: number;
    kode: string;
    nama: string;
    satuan: string | null;
    numerik: boolean;
}

interface BarisHasil {
    id: number;
    lab_order_item_id: number;
    lab_parameter_id: number;
    parameter: ParameterRingkas | null;
    nilai: string | null;
    nilai_numerik: number | null;
    satuan: string | null;
    bendera: string;
    catatan: string | null;
    tanggal_hasil: string | null;
    status: string;
}

interface BarisItem {
    id: number;
    lab_order_id: number;
    nama: string;
    bidang: string | null;
    sub_bidang: string | null;
    parameter_ids: number[];
    tarif: number | null;
    status: string;
    hasil: BarisHasil[];
}

interface OrderDetail {
    id: number;
    nomor: string;
    tanggal: string;
    status: string;
    cito: boolean;
    icd10: string | null;
    catatan: string | null;
    pasien: {
        id: number;
        nama: string;
        no_rm: string;
        tanggal_lahir: string | null;
        jenis_kelamin: string | null;
    } | null;
    pendaftaran: { id: number; nomor_register: string; tanggal_kujungan: string } | null;
    items: BarisItem[];
    parameter_diminta: Record<string, ParameterRingkas[]>;
}

interface Props {
    order: OrderDetail;
    canInput: boolean;
    canFinal: boolean;
}

const STATUS_LAB = ['draft', 'dikirim', 'sedang_diproses', 'selesai', 'dibatalkan'];

function benderaKelas(bendera: string): string {
    if (bendera.includes('kritis')) return 'bg-red-50 text-red-700 dark:bg-red-950/40 dark:text-red-200';
    if (bendera === 'normal') return 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200';
    if (bendera === 'rendah' || bendera === 'tinggi')
        return 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200';
    return 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300';
}

export default function LaboratoriumShow(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const { order, canInput, canFinal } = props;
    const [status, setStatus] = useState(order.status);
    const [nilaiPerItem, setNilaiPerItem] = useState<
        Record<number, { parameter: string; nilai: string; catatan: string }>
    >({});

    const ubahStatus = () =>
        router.put(`/pelayanan-penunjang/laboratorium/${order.id}/status`, { status }, { preserveScroll: true });

    const simpanHasil = (item: BarisItem) => {
        const masukan = nilaiPerItem[item.id];
        if (!masukan?.parameter || !masukan.nilai.trim()) return;
        router.post(
            `/pelayanan-penunjang/laboratorium/${order.id}/item/${item.id}/hasil`,
            {
                lab_parameter_id: Number(masukan.parameter),
                nilai: masukan.nilai,
                catatan: masukan.catatan || null,
            },
            { preserveScroll: true },
        );
    };

    return (
        <AppLayout>
            <div className="space-y-4">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">
                        {s.orderLab} — <span className="font-mono text-lg">{order.nomor}</span>
                        {order.cito ? (
                            <span className="ml-2 rounded bg-red-50 px-2 py-0.5 align-middle text-xs font-semibold text-red-700 dark:bg-red-950/40 dark:text-red-200">
                                CITO
                            </span>
                        ) : null}
                    </h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {order.pasien ? `${order.pasien.nama} (${order.pasien.no_rm})` : '—'} ·{' '}
                        {order.pendaftaran?.nomor_register ?? '—'} · {order.tanggal.slice(0, 10)}
                        {order.icd10 ? ` · ICD-10 ${order.icd10}` : ''}
                    </p>
                </div>
                <Flash />

                <section className="flex flex-wrap items-center gap-3 rounded-lg border border-stone-200 bg-white px-4 py-3 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <span className="text-sm">
                        <span className="font-medium">{s.statusOrder}:</span> {order.status.replaceAll('_', ' ')}
                    </span>
                    <select
                        value={status}
                        onChange={(e) => setStatus(e.target.value)}
                        aria-label={s.statusOrder}
                        className={`${inputCls} w-auto`}
                    >
                        {STATUS_LAB.map((st) => (
                            <option key={st} value={st}>
                                {st.replaceAll('_', ' ')}
                            </option>
                        ))}
                    </select>
                    <button
                        type="button"
                        className={btnSecondary}
                        onClick={ubahStatus}
                        disabled={status === order.status}
                    >
                        {s.ubah}
                    </button>
                </section>

                {order.items.map((item) => {
                    const diminta = order.parameter_diminta[String(item.id)] ?? [];
                    const masukan = nilaiPerItem[item.id] ?? { parameter: '', nilai: '', catatan: '' };
                    return (
                        <section
                            key={item.id}
                            className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900"
                        >
                            <h2 className="text-sm font-semibold">
                                {item.nama}
                                {item.bidang ? (
                                    <span className="font-normal text-stone-500"> · {item.bidang}</span>
                                ) : null}
                                {item.sub_bidang ? (
                                    <span className="font-normal text-stone-500"> · {item.sub_bidang}</span>
                                ) : null}
                            </h2>

                            {item.hasil.length > 0 ? (
                                <table className="mt-3 w-full table-fixed text-left text-sm">
                                    <colgroup>
                                        <col className="w-[28%]" />
                                        <col className="w-[20%]" />
                                        <col className="w-[14%]" />
                                        <col className="w-[13%]" />
                                        <col className="w-[15%]" />
                                        <col className="w-[10%]" />
                                    </colgroup>
                                    <thead>
                                        <tr className="border-b border-stone-200 dark:border-stone-800">
                                            <th className="px-2 py-2 text-xs font-semibold tracking-wider text-stone-500 uppercase">
                                                {s.parameter}
                                            </th>
                                            <th className="px-2 py-2 text-xs font-semibold tracking-wider text-stone-500 uppercase">
                                                {s.hasil}
                                            </th>
                                            <th className="px-2 py-2 text-xs font-semibold tracking-wider text-stone-500 uppercase">
                                                {s.bendera}
                                            </th>
                                            <th className="px-2 py-2 text-xs font-semibold tracking-wider text-stone-500 uppercase">
                                                {s.status}
                                            </th>
                                            <th className="px-2 py-2 text-xs font-semibold tracking-wider text-stone-500 uppercase">
                                                {s.catatan}
                                            </th>
                                            <th className="px-2 py-2 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase">
                                                {s.aksi}
                                            </th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {item.hasil.map((h) => (
                                            <tr
                                                key={h.id}
                                                className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                            >
                                                <td className="px-2 py-2 break-words">
                                                    {h.parameter
                                                        ? `${h.parameter.kode} — ${h.parameter.nama}`
                                                        : h.lab_parameter_id}
                                                </td>
                                                <td className="px-2 py-2 font-medium break-all">
                                                    {h.nilai ?? h.nilai_numerik ?? '—'}
                                                    {h.satuan ? (
                                                        <span className="text-stone-500"> {h.satuan}</span>
                                                    ) : null}
                                                </td>
                                                <td className="px-2 py-2">
                                                    <span
                                                        className={`inline-flex rounded-full px-2 py-0.5 text-[11px] font-medium ${benderaKelas(h.bendera)}`}
                                                    >
                                                        {h.bendera}
                                                    </span>
                                                </td>
                                                <td className="px-2 py-2">{h.status.replaceAll('_', ' ')}</td>
                                                <td className="px-2 py-2 break-words text-stone-600 dark:text-stone-300">
                                                    {h.catatan || '—'}
                                                </td>
                                                <td className="px-2 py-2 text-right">
                                                    {canFinal && h.status !== 'sudah_final' ? (
                                                        <button
                                                            type="button"
                                                            className={`${btnSecondary} px-2.5 py-1.5 text-xs`}
                                                            onClick={() =>
                                                                router.post(
                                                                    `/pelayanan-penunjang/laboratorium/${order.id}/hasil/${h.id}/final`,
                                                                    {},
                                                                    { preserveScroll: true },
                                                                )
                                                            }
                                                        >
                                                            {s.finalkan}
                                                        </button>
                                                    ) : (
                                                        '—'
                                                    )}
                                                </td>
                                            </tr>
                                        ))}
                                    </tbody>
                                </table>
                            ) : (
                                <p className="mt-2 text-sm text-stone-500">{s.belumAdaData}</p>
                            )}

                            {canInput && diminta.length > 0 ? (
                                <div className="mt-3 flex flex-wrap items-end gap-2 border-t border-stone-100 pt-3 dark:border-stone-800">
                                    <select
                                        value={masukan.parameter}
                                        onChange={(e) =>
                                            setNilaiPerItem((lama) => ({
                                                ...lama,
                                                [item.id]: { ...masukan, parameter: e.target.value },
                                            }))
                                        }
                                        aria-label={s.parameter}
                                        className={`${inputCls} w-56`}
                                    >
                                        <option value="">{s.pilih}</option>
                                        {diminta.map((p) => (
                                            <option key={p.id} value={p.id}>
                                                {p.kode} — {p.nama}
                                            </option>
                                        ))}
                                    </select>
                                    <input
                                        value={masukan.nilai}
                                        onChange={(e) =>
                                            setNilaiPerItem((lama) => ({
                                                ...lama,
                                                [item.id]: { ...masukan, nilai: e.target.value },
                                            }))
                                        }
                                        placeholder={s.nilai}
                                        aria-label={s.nilai}
                                        className={`${inputCls} w-40`}
                                    />
                                    <input
                                        value={masukan.catatan}
                                        onChange={(e) =>
                                            setNilaiPerItem((lama) => ({
                                                ...lama,
                                                [item.id]: { ...masukan, catatan: e.target.value },
                                            }))
                                        }
                                        placeholder={s.catatan}
                                        aria-label={s.catatan}
                                        className={`${inputCls} w-48`}
                                    />
                                    <button
                                        type="button"
                                        className={btnPrimary}
                                        onClick={() => simpanHasil(item)}
                                        disabled={!masukan.parameter || !masukan.nilai.trim()}
                                    >
                                        {s.simpan}
                                    </button>
                                </div>
                            ) : null}
                        </section>
                    );
                })}
            </div>
        </AppLayout>
    );
}
