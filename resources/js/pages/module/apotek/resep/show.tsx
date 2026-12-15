import { Form, Link, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnDanger, btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import { LencanaStatus, Panel, thCls } from '../../../../components/Keuangan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface ItemResep {
    id: number;
    kode_barang: string;
    nama_barang: string;
    qty: number;
    satuan: string | null;
    instruksi: string | null;
    signa: string | null;
}

interface Temuan {
    jenis: string;
    kode: number;
    label: string;
    pesan: string;
    context: Record<string, unknown>;
    bypassable: boolean;
}

interface AuditBypass {
    jenis: string;
    kode_barang: string;
    nama_barang: string;
    alasan: string;
    disetujui_oleh: number | null;
    pada: string | null;
}

interface ResepDetail {
    id: number;
    episode_type: string;
    episode_id: number | null;
    status: string;
    formularium: number;
    tanggal: string;
    pasien: { id: number; nama: string; no_rm: string } | null;
    items: ItemResep[];
    temuan: Temuan[];
    auditBypass: AuditBypass[];
    sudahMempotongStok: boolean;
}

interface Props {
    resep: ResepDetail;
    permissions: { verify: boolean; bypass: boolean; batal: boolean };
    sudahMempotongStok: boolean;
}

export default function ResepShow(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { resep, permissions } = props;
    const [lewati, setLewati] = useState<number[]>([]);
    const [alasan, setAlasan] = useState('');
    const verifikasi = useForm({ temuan_bypass: [] as number[], alasan_bypass: '' });

    const bisaVerifikasi = permissions.verify && resep.status === 'draf';

    const kirimVerifikasi = () => {
        verifikasi.transform((data) => ({
            ...data,
            temuan_bypass: lewati,
            alasan_bypass: alasan || undefined,
        }));
        verifikasi.post(`/apotek/resep/${resep.id}/verifikasi`, { preserveScroll: true });
    };

    return (
        <AppLayout>
            <Flash />
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">
                        {s.resepApotek} #{resep.id}
                    </h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {resep.tanggal} · F{resep.formularium}
                        {resep.pasien ? ` · ${resep.pasien.nama} (${resep.pasien.no_rm})` : ''}
                    </p>
                </div>
                <div className="flex items-center gap-2">
                    <LencanaStatus status={resep.status} />
                    <a
                        href={`/apotek/resep/${resep.id}/cetak`}
                        target="_blank"
                        rel="noreferrer"
                        className={btnSecondary}
                    >
                        Cetak
                    </a>
                    <Link href="/apotek/resep" className={btnSecondary}>
                        {s.kembali}
                    </Link>
                </div>
            </div>

            {resep.sudahMempotongStok ? (
                <p className="mt-3 inline-flex rounded-full bg-amber-50 px-3 py-1 text-xs font-medium text-amber-700 dark:bg-amber-900/40 dark:text-amber-200">
                    {s.sudahPotongStok}
                </p>
            ) : null}

            <div className="mt-4">
                <Panel judul={s.itemResep}>
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className={thCls}>{s.namaBarang}</th>
                                    <th className={`${thCls} text-right`}>{s.qtyLabel}</th>
                                    <th className={thCls}>{s.instruksi}</th>
                                    <th className={thCls}>{s.signa}</th>
                                </tr>
                            </thead>
                            <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                                {resep.items.map((it) => (
                                    <tr
                                        key={it.id}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-3 py-3">
                                            {it.nama_barang}
                                            <span className="block text-xs text-stone-500">{it.kode_barang}</span>
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {it.qty} {it.satuan ?? ''}
                                        </td>
                                        <td className="px-3 py-3">{it.instruksi ?? '—'}</td>
                                        <td className="px-3 py-3">{it.signa ?? '—'}</td>
                                    </tr>
                                ))}
                                {resep.items.length === 0 ? (
                                    <tr>
                                        <td colSpan={4} className="px-4 py-10 text-center text-stone-500">
                                            {s.belumAdaData}
                                        </td>
                                    </tr>
                                ) : null}
                            </tbody>
                        </table>
                    </div>
                </Panel>
            </div>

            <div className="mt-4">
                <Panel judul={s.temuanGerbang}>
                    {resep.temuan.length === 0 ? (
                        <p className="px-4 py-6 text-sm text-stone-500">{s.belumAdaData}</p>
                    ) : (
                        <ul className="divide-y divide-stone-100 dark:divide-stone-800">
                            {resep.temuan.map((t, i) => (
                                <li key={i} className="flex flex-wrap items-start gap-3 px-4 py-3 text-sm">
                                    <div className="min-w-0 flex-1">
                                        <p className="font-medium">{t.label}</p>
                                        <p className="text-stone-600 dark:text-stone-300">{t.pesan}</p>
                                    </div>
                                    {bisaVerifikasi && t.bypassable && permissions.bypass ? (
                                        <label className="flex shrink-0 cursor-pointer items-center gap-2 text-xs font-medium">
                                            <input
                                                type="checkbox"
                                                className="size-4 rounded border-stone-300 accent-teal-700"
                                                checked={lewati.includes(i)}
                                                onChange={(e) =>
                                                    setLewati((lama) =>
                                                        e.target.checked ? [...lama, i] : lama.filter((j) => j !== i),
                                                    )
                                                }
                                            />
                                            {s.lewatiTemuan}
                                        </label>
                                    ) : null}
                                </li>
                            ))}
                        </ul>
                    )}
                    {bisaVerifikasi ? (
                        <div className="border-t border-stone-100 px-4 py-4 dark:border-stone-800">
                            <div className="grid gap-3 sm:grid-cols-[1fr_auto] sm:items-end">
                                <Field label={s.alasanBypass} error={verifikasi.errors.alasan_bypass}>
                                    <input
                                        value={alasan}
                                        onChange={(e) => setAlasan(e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <button
                                    type="button"
                                    className={btnPrimary}
                                    disabled={verifikasi.processing}
                                    onClick={kirimVerifikasi}
                                >
                                    {verifikasi.processing ? s.memproses : s.verifikasiResep}
                                </button>
                            </div>
                        </div>
                    ) : null}
                </Panel>
            </div>

            {resep.auditBypass.length > 0 ? (
                <div className="mt-4">
                    <Panel judul={s.auditBypassLabel}>
                        <ul className="divide-y divide-stone-100 text-sm dark:divide-stone-800">
                            {resep.auditBypass.map((a, i) => (
                                <li key={i} className="px-4 py-3">
                                    <span className="font-medium">
                                        {a.jenis} — {a.nama_barang}
                                    </span>
                                    <span className="block text-stone-500">
                                        {a.alasan}
                                        {a.pada ? ` · ${a.pada}` : ''}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    </Panel>
                </div>
            ) : null}

            {permissions.batal && resep.status !== 'dibatalkan' ? (
                <div className="mt-4">
                    <Panel judul={s.batalResep}>
                        <Form action={`/apotek/resep/${resep.id}/batal`} method="post" className="px-4 py-4">
                            {({ errors, processing }) => (
                                <div className="flex flex-wrap items-end gap-2">
                                    <div className="min-w-56 flex-1">
                                        <Field label={s.catatan} error={errors.catatan}>
                                            <input name="catatan" required minLength={5} className={inputCls} />
                                        </Field>
                                    </div>
                                    <button type="submit" className={btnDanger} disabled={processing}>
                                        {processing ? s.memproses : s.batalResep}
                                    </button>
                                </div>
                            )}
                        </Form>
                    </Panel>
                </div>
            ) : null}
        </AppLayout>
    );
}
