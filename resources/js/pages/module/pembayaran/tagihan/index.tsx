import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import { LencanaStatus, Panel, rupiah, thCls } from '../../../../components/Keuangan';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface Komponen {
    kategori: string;
    total: number;
}

interface BarisTagihan {
    id: number;
    nomor: string;
    tanggal: string;
    jenis: number;
    potongan: number;
    ppn: number;
    pembulatan: number;
    total: number;
    terkunci: boolean;
    komponen: Komponen[];
}

interface Kunjungan {
    id: number;
    nomor_register: string;
    nomor_rm: string;
    tanggal_kujungan: string;
}

interface Props {
    tagihans: Paged<BarisTagihan>;
    kunjungans: Kunjungan[];
    dokters: { id: number; nama: string }[];
    filters: { terkunci: boolean | null };
}

const KATEGORI = [
    'administrasi',
    'prosedur_non_bedah',
    'prosedur_bedah',
    'konsultasi',
    'tenaga_ahli',
    'keperawatan',
    'penunjang',
    'radiologi',
    'laboratorium',
    'bank_darah',
    'rehab_medik',
    'akomodasi',
    'akomodasi_intensif',
    'obat',
    'alkes',
    'bmhp',
    'sewa_alat',
];

const JENIS_DISKON = ['umum', 'administrasi', 'dokter', 'sarana', 'paramedis'];

export default function Tagihan(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const izin = page.props.auth.permissions;
    const bolehBuat = izin.includes('tagihan.create');
    const { tagihans, kunjungans } = props;

    const [diskonDokter, setDiskonDokter] = useState<Record<number, boolean>>({});

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.tagihanPasien}</h1>

            {bolehBuat ? (
                <div className="mt-4">
                    <Panel judul={s.buatTagihan}>
                        <Form action="/pembayaran/tagihan" method="post" className="px-4 py-4">
                            {({ errors, processing }) => (
                                <div className="flex flex-wrap items-end gap-3">
                                    <div className="min-w-64 flex-1">
                                        <Field label={s.kunjunganFinal} error={errors.pendaftaran_id}>
                                            <select name="pendaftaran_id" required defaultValue="" className={inputCls}>
                                                <option value="">{s.pilih}</option>
                                                {kunjungans.map((k) => (
                                                    <option key={k.id} value={k.id}>
                                                        {k.nomor_register} · {k.nomor_rm} · {k.tanggal_kujungan}
                                                    </option>
                                                ))}
                                            </select>
                                        </Field>
                                    </div>
                                    <div className="w-44">
                                        <Field label={s.potongan} error={errors.potongan}>
                                            <input name="potongan" type="number" min={0} className={inputCls} />
                                        </Field>
                                    </div>
                                    <button type="submit" className={btnPrimary} disabled={processing}>
                                        {processing ? s.memproses : s.buatTagihan}
                                    </button>
                                </div>
                            )}
                        </Form>
                    </Panel>
                </div>
            ) : null}

            <div className="mt-4 space-y-4">
                {tagihans.data.map((t) => (
                    <Panel
                        key={t.id}
                        judul={`${t.nomor} · ${t.tanggal} · ${rupiah(t.total)}`}
                        kanan={
                            <LencanaStatus
                                status={t.terkunci ? 'terkunci' : 'terbuka'}
                                label={t.terkunci ? s.kunciTagihan : s.status}
                            />
                        }
                    >
                        <div className="overflow-x-auto">
                            <table className="w-full text-left text-sm">
                                <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                    <tr>
                                        <th className={thCls}>{s.komponenTagihan}</th>
                                        <th className={`${thCls} text-right`}>{s.totalSeluruh}</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {t.komponen.map((k) => (
                                        <tr
                                            key={k.kategori}
                                            className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                        >
                                            <td className="px-3 py-2.5">{k.kategori}</td>
                                            <td className="px-3 py-2.5 text-right whitespace-nowrap">
                                                {rupiah(k.total)}
                                            </td>
                                        </tr>
                                    ))}
                                    {t.komponen.length === 0 ? (
                                        <tr>
                                            <td colSpan={2} className="px-4 py-6 text-center text-stone-500">
                                                {s.belumAdaData}
                                            </td>
                                        </tr>
                                    ) : null}
                                </tbody>
                            </table>
                        </div>
                        <p className="border-t border-stone-100 px-4 py-2.5 text-xs text-stone-500 dark:border-stone-800">
                            {s.potongan}: {rupiah(t.potongan)} · PPN: {rupiah(t.ppn)} · {s.pembulatan ?? ''}{' '}
                            {rupiah(t.pembulatan)}
                        </p>

                        {bolehBuat && !t.terkunci ? (
                            <div className="grid gap-4 border-t border-stone-100 px-4 py-4 lg:grid-cols-2 dark:border-stone-800">
                                <Form action={`/pembayaran/tagihan/${t.id}/rincian`} method="post">
                                    {({ errors, processing }) => (
                                        <div className="flex flex-wrap items-end gap-2">
                                            <div className="min-w-44 flex-1">
                                                <Field label={s.komponenTagihan} error={errors.kategori}>
                                                    <select
                                                        name="kategori"
                                                        required
                                                        defaultValue="administrasi"
                                                        className={inputCls}
                                                    >
                                                        {KATEGORI.map((k) => (
                                                            <option key={k} value={k}>
                                                                {k}
                                                            </option>
                                                        ))}
                                                    </select>
                                                </Field>
                                            </div>
                                            <div className="w-36">
                                                <Field label={s.totalSeluruh} error={errors.total}>
                                                    <input
                                                        name="total"
                                                        type="number"
                                                        min={0}
                                                        required
                                                        className={inputCls}
                                                    />
                                                </Field>
                                            </div>
                                            <button type="submit" className={btnSecondary} disabled={processing}>
                                                {s.tambahRincian}
                                            </button>
                                        </div>
                                    )}
                                </Form>

                                <Form action={`/pembayaran/tagihan/${t.id}/diskon`} method="post">
                                    {({ errors, processing }) => (
                                        <div className="flex flex-wrap items-end gap-2">
                                            <div className="w-36">
                                                <Field label={s.jenisDiskon} error={errors.jenis}>
                                                    <select
                                                        name="jenis"
                                                        required
                                                        defaultValue="umum"
                                                        className={inputCls}
                                                        onChange={(e) =>
                                                            setDiskonDokter((lama) => ({
                                                                ...lama,
                                                                [t.id]: e.target.value === 'dokter',
                                                            }))
                                                        }
                                                    >
                                                        {JENIS_DISKON.map((j) => (
                                                            <option key={j} value={j}>
                                                                {j}
                                                            </option>
                                                        ))}
                                                    </select>
                                                </Field>
                                            </div>
                                            <div className="w-32">
                                                <Field label={s.totalSeluruh} error={errors.total}>
                                                    <input
                                                        name="total"
                                                        type="number"
                                                        min={0}
                                                        required
                                                        className={inputCls}
                                                    />
                                                </Field>
                                            </div>
                                            {diskonDokter[t.id] ? (
                                                <div className="w-44">
                                                    <Field label={s.dokter} error={errors.dokter_id}>
                                                        <select
                                                            name="dokter_id"
                                                            required
                                                            defaultValue=""
                                                            className={inputCls}
                                                        >
                                                            <option value="">{s.pilih}</option>
                                                            {props.dokters.map((d) => (
                                                                <option key={d.id} value={d.id}>
                                                                    {d.nama}
                                                                </option>
                                                            ))}
                                                        </select>
                                                    </Field>
                                                </div>
                                            ) : null}
                                            <div className="min-w-44 flex-1">
                                                <Field label={s.alasanDiskon} error={errors.alasan}>
                                                    <input name="alasan" required className={inputCls} />
                                                </Field>
                                            </div>
                                            <button type="submit" className={btnSecondary} disabled={processing}>
                                                {s.tambahDiskon}
                                            </button>
                                        </div>
                                    )}
                                </Form>

                                <div>
                                    <button
                                        type="button"
                                        className={btnPrimary}
                                        onClick={() =>
                                            router.post(
                                                `/pembayaran/tagihan/${t.id}/kunci`,
                                                {},
                                                { preserveScroll: true },
                                            )
                                        }
                                    >
                                        {s.kunciTagihan}
                                    </button>
                                </div>
                            </div>
                        ) : null}
                    </Panel>
                ))}
                {tagihans.data.length === 0 ? (
                    <p className="rounded-lg border border-stone-200 bg-white px-4 py-10 text-center text-sm text-stone-500 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        {s.belumAdaData}
                    </p>
                ) : null}
            </div>
        </AppLayout>
    );
}
