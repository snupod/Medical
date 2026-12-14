import { Form, router, usePage } from '@inertiajs/react';

import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../components/Controls';
import { LencanaStatus, Panel, rupiah, thCls } from '../../../components/Keuangan';
import AppLayout from '../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../types';

interface BarisBilling {
    id: number;
    pendaftaran_id: number;
    pasien_id: number | null;
    tanggal_masuk: string;
    tanggal_keluar: string | null;
    nama_ruang: string | null;
    kelas: string | null;
    total_akomodasi: number;
    total_visite: number;
    total_tindakan: number;
    total_obat: number;
    total: number;
    status: string;
}

interface OpsiIdNama {
    id: number;
    nama: string;
}

interface Kunjungan {
    id: number;
    nomor_register: string;
    nomor_rm: string;
    tanggal_kujungan: string;
}

interface Props {
    daftar: Paged<BarisBilling>;
    ruangans: OpsiIdNama[];
    pasiens: OpsiIdNama[];
    pendaftarans: Kunjungan[];
}

export default function Billing(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const izin = page.props.auth.permissions;
    const bolehGabung = izin.includes('billing.gabung');
    const bolehKunci = izin.includes('billing.kunci');
    const { daftar } = props;

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.billingGabungan}</h1>

            {bolehGabung ? (
                <div className="mt-4">
                    <Panel judul={s.gabungBilling}>
                        <Form action="/billing" method="post" className="px-4 py-4">
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                                        <Field label={s.pendaftaran} error={errors.pendaftaran_id}>
                                            <select name="pendaftaran_id" required defaultValue="" className={inputCls}>
                                                <option value="">{s.pilih}</option>
                                                {props.pendaftarans.map((k) => (
                                                    <option key={k.id} value={k.id}>
                                                        {k.nomor_register} · {k.nomor_rm} · {k.tanggal_kujungan}
                                                    </option>
                                                ))}
                                            </select>
                                        </Field>
                                        <Field label={s.pasien} error={errors.pasien_id}>
                                            <select name="pasien_id" defaultValue="" className={inputCls}>
                                                <option value="">{s.pilih}</option>
                                                {props.pasiens.map((p) => (
                                                    <option key={p.id} value={p.id}>
                                                        {p.nama}
                                                    </option>
                                                ))}
                                            </select>
                                        </Field>
                                        <Field label={s.tanggalMulai} error={errors.tanggal_masuk}>
                                            <input name="tanggal_masuk" type="date" required className={inputCls} />
                                        </Field>
                                        <Field label={s.tanggalSelesai} error={errors.tanggal_keluar}>
                                            <input name="tanggal_keluar" type="date" className={inputCls} />
                                        </Field>
                                        <Field label={s.namaRuang} error={errors.nama_ruang}>
                                            <input name="nama_ruang" list="pilihan-ruang" className={inputCls} />
                                            <datalist id="pilihan-ruang">
                                                {props.ruangans.map((r) => (
                                                    <option key={r.id} value={r.nama} />
                                                ))}
                                            </datalist>
                                        </Field>
                                        <Field label={s.kelas} error={errors.kelas}>
                                            <input name="kelas" className={inputCls} />
                                        </Field>
                                        <Field label={s.tarafPerHari} error={errors.tarif_per_hari}>
                                            <input name="tarif_per_hari" type="number" min={0} className={inputCls} />
                                        </Field>
                                        <Field label={s.totalVisite} error={errors.total_visite}>
                                            <input name="total_visite" type="number" min={0} className={inputCls} />
                                        </Field>
                                        <Field label={s.totalTindakan} error={errors.total_tindakan}>
                                            <input name="total_tindakan" type="number" min={0} className={inputCls} />
                                        </Field>
                                        <Field label={s.totalObat} error={errors.total_obat}>
                                            <input name="total_obat" type="number" min={0} className={inputCls} />
                                        </Field>
                                    </div>
                                    <div className="mt-4 flex justify-end">
                                        <button type="submit" className={btnPrimary} disabled={processing}>
                                            {processing ? s.memproses : s.gabungBilling}
                                        </button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </Panel>
                </div>
            ) : null}

            <div className="mt-4">
                <Panel judul={s.billingGabungan}>
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className={thCls}>{s.periode}</th>
                                    <th className={thCls}>{s.namaRuang}</th>
                                    <th className={`${thCls} text-right`}>{s.totalAkomodasi}</th>
                                    <th className={`${thCls} text-right`}>{s.totalVisite}</th>
                                    <th className={`${thCls} text-right`}>{s.totalTindakan}</th>
                                    <th className={`${thCls} text-right`}>{s.totalObat}</th>
                                    <th className={`${thCls} text-right`}>{s.totalSeluruh}</th>
                                    <th className={thCls}>{s.status}</th>
                                    <th className={`${thCls} text-right`}>{s.aksi}</th>
                                </tr>
                            </thead>
                            <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                                {daftar.data.map((b) => (
                                    <tr
                                        key={b.id}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-3 py-3 whitespace-nowrap">
                                            {b.tanggal_masuk} s/d {b.tanggal_keluar ?? b.tanggal_masuk}
                                        </td>
                                        <td className="px-3 py-3">
                                            {b.nama_ruang ?? '—'}
                                            {b.kelas ? ` · ${b.kelas}` : ''}
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {rupiah(b.total_akomodasi)}
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {rupiah(b.total_visite)}
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {rupiah(b.total_tindakan)}
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {rupiah(b.total_obat)}
                                        </td>
                                        <td className="px-3 py-3 text-right font-medium whitespace-nowrap">
                                            {rupiah(b.total)}
                                        </td>
                                        <td className="px-3 py-3">
                                            <LencanaStatus status={b.status} />
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {bolehKunci && b.status !== 'terkunci' ? (
                                                <button
                                                    type="button"
                                                    className={btnSecondary}
                                                    onClick={() =>
                                                        router.post(
                                                            `/billing/${b.id}/kunci`,
                                                            {},
                                                            { preserveScroll: true },
                                                        )
                                                    }
                                                >
                                                    {s.kunciTagihan}
                                                </button>
                                            ) : (
                                                '—'
                                            )}
                                        </td>
                                    </tr>
                                ))}
                                {daftar.data.length === 0 ? (
                                    <tr>
                                        <td colSpan={9} className="px-4 py-10 text-center text-stone-500">
                                            {s.belumAdaData}
                                        </td>
                                    </tr>
                                ) : null}
                            </tbody>
                        </table>
                    </div>
                </Panel>
            </div>
        </AppLayout>
    );
}
