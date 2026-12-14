import { Form, usePage } from '@inertiajs/react';

import { kamus } from '../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../components/Controls';
import { LencanaStatus, Panel, thCls } from '../../../components/Keuangan';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface StokDepo {
    kode_barang: string;
    nama_barang: string;
    satuan: string;
    qty: number;
}

interface BarisDepo {
    id: number;
    kode: string;
    nama: string;
    ruang: string | null;
    aktif: boolean;
    stoks: StokDepo[];
}

interface Props {
    daftar: BarisDepo[];
    ruangans: { id: number; nama: string }[];
}

export default function Depo(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const izin = page.props.auth.permissions;
    const bolehKelola = izin.includes('depo.kelola');
    const bolehDistribusi = izin.includes('depo.distribusi');

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.depoFarmasi}</h1>

            {bolehKelola ? (
                <div className="mt-4">
                    <Panel judul={s.tambahDepo}>
                        <Form action="/depo" method="post" className="px-4 py-4">
                            {({ errors, processing }) => (
                                <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                                    <Field label={s.kodeDepo} error={errors.kode}>
                                        <input name="kode" required className={inputCls} />
                                    </Field>
                                    <Field label={s.namaDepo} error={errors.nama}>
                                        <input name="nama" required className={inputCls} />
                                    </Field>
                                    <Field label={s.ruang} error={errors.ruang}>
                                        <input name="ruang" list="pilihan-ruang-depo" className={inputCls} />
                                        <datalist id="pilihan-ruang-depo">
                                            {(props.ruangans ?? []).map((r) => (
                                                <option key={r.id} value={r.nama} />
                                            ))}
                                        </datalist>
                                    </Field>
                                    <div className="flex items-end">
                                        <button type="submit" className={btnPrimary} disabled={processing}>
                                            {processing ? s.memproses : s.tambahDepo}
                                        </button>
                                    </div>
                                </div>
                            )}
                        </Form>
                    </Panel>
                </div>
            ) : null}

            <div className="mt-4 space-y-4">
                {props.daftar.map((d) => (
                    <Panel
                        key={d.id}
                        judul={`${d.kode} — ${d.nama}${d.ruang ? ` · ${d.ruang}` : ''}`}
                        kanan={<LencanaStatus status={d.aktif ? 'aktif' : 'nonaktif'} />}
                    >
                        <div className="overflow-x-auto">
                            <table className="w-full text-left text-sm">
                                <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                    <tr>
                                        <th className={thCls}>{s.namaBarang}</th>
                                        <th className={`${thCls} text-right`}>{s.jumlah}</th>
                                        <th className={thCls}>{s.satuan}</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {d.stoks.map((st) => (
                                        <tr
                                            key={st.kode_barang}
                                            className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                        >
                                            <td className="px-3 py-2.5">
                                                {st.nama_barang}
                                                <span className="block text-xs text-stone-500">{st.kode_barang}</span>
                                            </td>
                                            <td className="px-3 py-2.5 text-right whitespace-nowrap">{st.qty}</td>
                                            <td className="px-3 py-2.5">{st.satuan}</td>
                                        </tr>
                                    ))}
                                    {d.stoks.length === 0 ? (
                                        <tr>
                                            <td colSpan={3} className="px-4 py-6 text-center text-stone-500">
                                                {s.belumAdaData}
                                            </td>
                                        </tr>
                                    ) : null}
                                </tbody>
                            </table>
                        </div>

                        {bolehKelola || bolehDistribusi ? (
                            <div className="grid gap-4 border-t border-stone-100 px-4 py-4 lg:grid-cols-2 dark:border-stone-800">
                                {bolehKelola ? (
                                    <Form action={`/depo/${d.id}/stok`} method="post">
                                        {({ errors, processing }) => (
                                            <div className="flex flex-wrap items-end gap-2">
                                                <div className="w-36">
                                                    <Field label={s.kodeBarang} error={errors.kode_barang}>
                                                        <input name="kode_barang" required className={inputCls} />
                                                    </Field>
                                                </div>
                                                <div className="min-w-36 flex-1">
                                                    <Field label={s.namaBarang} error={errors.nama_barang}>
                                                        <input name="nama_barang" className={inputCls} />
                                                    </Field>
                                                </div>
                                                <div className="w-24">
                                                    <Field label={s.satuan} error={errors.satuan}>
                                                        <input name="satuan" placeholder="pcs" className={inputCls} />
                                                    </Field>
                                                </div>
                                                <div className="w-24">
                                                    <Field label={s.qtyLabel} error={errors.qty}>
                                                        <input
                                                            name="qty"
                                                            type="number"
                                                            min={0}
                                                            step="any"
                                                            required
                                                            className={inputCls}
                                                        />
                                                    </Field>
                                                </div>
                                                <button type="submit" className={btnSecondary} disabled={processing}>
                                                    {s.tambahStokDepo}
                                                </button>
                                            </div>
                                        )}
                                    </Form>
                                ) : null}
                                {bolehDistribusi ? (
                                    <Form action={`/depo/${d.id}/distribusi`} method="post">
                                        {({ errors, processing }) => (
                                            <div className="flex flex-wrap items-end gap-2">
                                                <div className="w-36">
                                                    <Field label={s.kodeBarang} error={errors.kode_barang}>
                                                        <input name="kode_barang" required className={inputCls} />
                                                    </Field>
                                                </div>
                                                <div className="w-24">
                                                    <Field label={s.qtyLabel} error={errors.qty}>
                                                        <input
                                                            name="qty"
                                                            type="number"
                                                            min={0}
                                                            step="any"
                                                            required
                                                            className={inputCls}
                                                        />
                                                    </Field>
                                                </div>
                                                <div className="min-w-36 flex-1">
                                                    <Field label={s.noRawat} error={errors.no_rawat}>
                                                        <input name="no_rawat" className={inputCls} />
                                                    </Field>
                                                </div>
                                                <button type="submit" className={btnSecondary} disabled={processing}>
                                                    {s.distribusiDepo}
                                                </button>
                                            </div>
                                        )}
                                    </Form>
                                ) : null}
                            </div>
                        ) : null}
                    </Panel>
                ))}
                {props.daftar.length === 0 ? (
                    <p className="rounded-lg border border-stone-200 bg-white px-4 py-10 text-center text-sm text-stone-500 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                        {s.belumAdaData}
                    </p>
                ) : null}
            </div>
        </AppLayout>
    );
}
