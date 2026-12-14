import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, Flash, inputCls } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface BarisItem {
    id: number;
    radiologi_order_id: number;
    nama_pemeriksaan: string;
    pemeriksaan_id: number | null;
    jenis_id: number | null;
    ruang_id: string | null;
    tarif: number | null;
}

interface BarisHasil {
    id: number;
    radiologi_order_id: number;
    radiologi_order_item_id: number | null;
    temuan: string | null;
    kesan: string | null;
    abnormal: boolean;
    study_instance_uid: string | null;
    dibaca_oleh: number | null;
    dibaca_pada: string | null;
}

interface OrderDetail {
    id: number;
    episode_type: string;
    episode_id: number | null;
    pasien_id: number | null;
    pendaftaran_id: number | null;
    dokter_id: number | null;
    modality: string | null;
    prioritas: string;
    tanggal: string;
    target_baca: string | null;
    status: string;
    hamil: boolean | null;
    berat_badan_kg: number | null;
    catatan: string | null;
    pasien: {
        id: number;
        nama: string;
        no_rm: string;
        tanggal_lahir: string | null;
        jenis_kelamin: string | null;
    } | null;
    pendaftaran: { id: number; nomor_register: string; tanggal_kujungan: string } | null;
    dokter: { id: number; nama: string } | null;
    items: BarisItem[];
    hasils: BarisHasil[];
}

interface Props {
    order: OrderDetail;
    permissions: { verifikasi: boolean; baca: boolean; batal: boolean };
}

export default function RadiologiShow(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    const { order, permissions } = props;

    const [temuan, setTemuan] = useState('');
    const [kesan, setKesan] = useState('');
    const [abnormal, setAbnormal] = useState(false);
    const [studyUid, setStudyUid] = useState('');
    const [catatanBatal, setCatatanBatal] = useState('');
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const sebagai = (label: string, nilai: string | null | undefined) => (
        <div key={label}>
            <dt className="text-xs font-medium text-stone-500">{label}</dt>
            <dd className="font-medium break-words">{nilai || '—'}</dd>
        </div>
    );

    const baca = () => {
        setMengirim(true);
        setGalat({});
        router.post(
            `/pelayanan-penunjang/radiologi/${order.id}/baca`,
            { temuan, kesan, abnormal, study_instance_uid: studyUid || null },
            {
                preserveScroll: true,
                onError: (e) => setGalat(e),
                onFinish: () => setMengirim(false),
            },
        );
    };

    const batal = () => {
        setMengirim(true);
        setGalat({});
        router.post(
            `/pelayanan-penunjang/radiologi/${order.id}/batal`,
            { catatan: catatanBatal },
            {
                preserveScroll: true,
                onError: (e) => setGalat(e),
                onFinish: () => setMengirim(false),
            },
        );
    };

    return (
        <AppLayout>
            <div className="space-y-4">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">
                        {s.orderRadiologi} — <span className="font-mono text-lg">#{order.id}</span>
                    </h1>
                    <p className="mt-1 text-sm text-stone-500">
                        {order.pasien ? `${order.pasien.nama} (${order.pasien.no_rm})` : '—'} ·{' '}
                        {order.pendaftaran?.nomor_register ?? '—'}
                    </p>
                </div>
                <Flash />

                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <dl className="grid gap-x-4 gap-y-2 text-sm sm:grid-cols-2 lg:grid-cols-4">
                        {[
                            sebagai(s.tanggal, order.tanggal.slice(0, 10)),
                            sebagai(s.priority, order.prioritas),
                            sebagai(s.modality, order.modality),
                            sebagai(s.status, order.status.replaceAll('_', ' ')),
                            sebagai(s.dokter, order.dokter?.nama),
                            sebagai(s.hamil, order.hamil == null ? null : order.hamil ? s.ya : s.tidakPunya),
                            sebagai(s.beratBadan, order.berat_badan_kg == null ? null : `${order.berat_badan_kg} kg`),
                            sebagai(s.catatan, order.catatan),
                        ]}
                    </dl>
                    <div className="mt-3 flex flex-wrap gap-2">
                        <span className="text-sm font-medium">{s.radiologi}:</span>
                        {order.items.map((i) => (
                            <span
                                key={i.id}
                                className="rounded bg-stone-100 px-2 py-0.5 text-xs font-medium dark:bg-stone-800"
                            >
                                {i.nama_pemeriksaan}
                            </span>
                        ))}
                    </div>
                    {permissions.verifikasi && order.status !== 'selesai' && order.status !== 'dibatalkan' ? (
                        <div className="mt-3">
                            <button
                                type="button"
                                className={btnPrimary}
                                onClick={() =>
                                    router.post(
                                        `/pelayanan-penunjang/radiologi/${order.id}/verifikasi`,
                                        {},
                                        { preserveScroll: true },
                                    )
                                }
                            >
                                <i className="fa-solid fa-circle-check" aria-hidden="true" />
                                {s.verifikasiOrder}
                            </button>
                        </div>
                    ) : null}
                </section>

                {order.hasils.length > 0 ? (
                    <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <h2 className="mb-2 text-sm font-semibold">{s.hasil}</h2>
                        {order.hasils.map((h) => (
                            <div
                                key={h.id}
                                className="border-b border-stone-100 py-2 text-sm last:border-0 dark:border-stone-800"
                            >
                                <p className="font-medium">
                                    {s.temuan}: <span className="font-normal">{h.temuan || '—'}</span>
                                </p>
                                <p className="font-medium">
                                    {s.kesan}: <span className="font-normal">{h.kesan || '—'}</span>
                                </p>
                                <p className="text-xs text-stone-500">
                                    {h.abnormal ? s.abnormal : s.normal} · {h.dibaca_pada?.slice(0, 16) ?? ''}
                                    {h.study_instance_uid ? ` · ${h.study_instance_uid}` : ''}
                                </p>
                            </div>
                        ))}
                    </section>
                ) : null}

                {permissions.baca && order.status !== 'dibatalkan' ? (
                    <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        <h2 className="mb-3 text-sm font-semibold">{s.bacaHasil}</h2>
                        <div className="grid gap-4">
                            <label className="block">
                                <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">
                                    {s.temuan} *
                                </span>
                                <textarea
                                    value={temuan}
                                    onChange={(e) => setTemuan(e.target.value)}
                                    rows={3}
                                    maxLength={5000}
                                    className={inputCls}
                                />
                                {galat.temuan ? (
                                    <span className="mt-1 block text-xs font-medium text-red-700">{galat.temuan}</span>
                                ) : null}
                            </label>
                            <label className="block">
                                <span className="mb-1 block text-sm font-medium text-stone-700 dark:text-stone-200">
                                    {s.kesan} *
                                </span>
                                <textarea
                                    value={kesan}
                                    onChange={(e) => setKesan(e.target.value)}
                                    rows={3}
                                    maxLength={5000}
                                    className={inputCls}
                                />
                                {galat.kesan ? (
                                    <span className="mt-1 block text-xs font-medium text-red-700">{galat.kesan}</span>
                                ) : null}
                            </label>
                            <div className="flex flex-wrap items-end gap-3">
                                <label className="flex items-center gap-2 pb-2 text-sm font-medium text-stone-700 dark:text-stone-200">
                                    <input
                                        type="checkbox"
                                        checked={abnormal}
                                        onChange={(e) => setAbnormal(e.target.checked)}
                                        className="size-4 accent-teal-700"
                                    />
                                    {s.abnormal}
                                </label>
                                <input
                                    value={studyUid}
                                    onChange={(e) => setStudyUid(e.target.value)}
                                    placeholder="Study UID"
                                    maxLength={100}
                                    aria-label="Study UID"
                                    className={`${inputCls} w-64`}
                                />
                                <button
                                    type="button"
                                    className={btnPrimary}
                                    onClick={baca}
                                    disabled={mengirim || !temuan.trim() || !kesan.trim()}
                                >
                                    {mengirim ? s.menyimpan : s.simpan}
                                </button>
                            </div>
                        </div>
                    </section>
                ) : null}

                {permissions.batal && order.status !== 'dibatalkan' && order.status !== 'selesai' ? (
                    <section className="rounded-lg border border-red-200 bg-white px-4 py-4 shadow-sm dark:border-red-900 dark:bg-stone-900">
                        <h2 className="mb-3 text-sm font-semibold text-red-700 dark:text-red-300">{s.batalOrder}</h2>
                        <div className="flex flex-wrap items-end gap-2">
                            <input
                                value={catatanBatal}
                                onChange={(e) => setCatatanBatal(e.target.value)}
                                placeholder={s.catatan}
                                maxLength={1000}
                                aria-label={s.catatan}
                                className={`${inputCls} max-w-md flex-1`}
                            />
                            <button
                                type="button"
                                className="inline-flex items-center justify-center gap-2 rounded-md border border-red-300 bg-white px-4 py-2 text-sm font-medium text-red-700 shadow-sm hover:bg-red-50 disabled:cursor-not-allowed disabled:opacity-50 dark:border-red-900 dark:bg-stone-800 dark:hover:bg-red-950/40"
                                onClick={batal}
                                disabled={mengirim || catatanBatal.trim().length < 5}
                            >
                                {s.batalOrder}
                            </button>
                        </div>
                        {galat.catatan ? (
                            <p className="mt-1 text-xs font-medium text-red-700">{galat.catatan}</p>
                        ) : null}
                    </section>
                ) : null}
            </div>
        </AppLayout>
    );
}
