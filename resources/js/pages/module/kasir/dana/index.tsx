import { Form, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { btnDanger, btnPrimary, btnSecondary, Field, Flash, inputCls } from '../../../../components/Controls';
import { LencanaStatus, Panel, rupiah, thCls } from '../../../../components/Keuangan';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface BarisPiutang {
    id: number;
    nomor: string;
    pasien_id: number | null;
    nama_pasien: string | null;
    no_rm: string | null;
    total: number;
    terbayar: number;
    status: string;
    tanggal: string;
    keterangan: string | null;
}

interface BarisDeposit {
    id: number;
    nomor: string;
    pasien_id: number | null;
    nama_pasien: string | null;
    jenis: string;
    nominal: number;
    saldo: number;
    tanggal: string;
    referensi: string | null;
}

interface BarisVa {
    id: number;
    nomor: string;
    akun: string;
    sub_akun: string | null;
    nominal: number;
    bank: string | null;
    status: string;
    berakhir_pada: string | null;
    dibayar_pada: string | null;
    dibayar_nominal: number | null;
    nomor_tagihan: string | null;
}

interface PasienOpsi {
    id: number;
    nama: string;
    no_rm: string;
}

interface TagihanOpsi {
    id: number;
    nomor: string;
    total: unknown;
}

interface Props {
    piutangs: Paged<BarisPiutang>;
    deposits: Paged<BarisDeposit>;
    va: Paged<BarisVa>;
    pasiens: PasienOpsi[];
    pendaftarans: { id: number; nomor_register: string }[];
    tagihansTerkunci: TagihanOpsi[];
}

export default function Dana(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const izin = page.props.auth.permissions;
    const bolehPiutang = izin.includes('kasir.piutang_create');
    const bolehLunasi = izin.includes('kasir.piutang_lunasi');
    const bolehDeposit = izin.includes('kasir.deposit');
    const bolehVa = izin.includes('kasir.virtual_account');
    const { piutangs, deposits, va } = props;

    const [angsuran, setAngsuran] = useState<Record<number, string>>({});
    const [bayarVa, setBayarVa] = useState<Record<number, string>>({});

    const pilihanPasien = (name: string, wajib = true) => (
        <Field label={s.pasien}>
            <select name={name} required={wajib} defaultValue="" className={inputCls}>
                <option value="">{s.pilih}</option>
                {props.pasiens.map((p) => (
                    <option key={p.id} value={p.id}>
                        {p.nama} · {p.no_rm}
                    </option>
                ))}
            </select>
        </Field>
    );

    return (
        <AppLayout>
            <Flash />
            <h1 className="mt-2 text-2xl font-bold">{s.danaPasien}</h1>

            <div className="mt-4 space-y-4">
                <Panel judul={s.piutang}>
                    {bolehPiutang ? (
                        <Form
                            action="/dana/piutang"
                            method="post"
                            className="border-b border-stone-100 px-4 py-4 dark:border-stone-800"
                        >
                            {({ errors, processing }) => (
                                <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-5">
                                    <div>
                                        {pilihanPasien('pasien_id')}
                                        {errors.pasien_id ? (
                                            <p className="mt-1 text-xs text-red-700">{errors.pasien_id}</p>
                                        ) : null}
                                    </div>
                                    <Field label={s.tagihanPasien} error={errors.pembayaran_tagihan_id}>
                                        <select name="pembayaran_tagihan_id" defaultValue="" className={inputCls}>
                                            <option value="">{s.kosong}</option>
                                            {props.tagihansTerkunci.map((t) => (
                                                <option key={t.id} value={t.id}>
                                                    {t.nomor} · {rupiah(Number(t.total) || 0)}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                    <Field label={s.totalSeluruh} error={errors.total}>
                                        <input
                                            name="total"
                                            type="number"
                                            min={0}
                                            step="any"
                                            required
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.keteranganBerkas} error={errors.keterangan}>
                                        <input name="keterangan" className={inputCls} />
                                    </Field>
                                    <div className="flex items-end">
                                        <button type="submit" className={btnPrimary} disabled={processing}>
                                            {processing ? s.memproses : s.piutang}
                                        </button>
                                    </div>
                                </div>
                            )}
                        </Form>
                    ) : null}
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className={thCls}>{s.nomor}</th>
                                    <th className={thCls}>{s.pasien}</th>
                                    <th className={`${thCls} text-right`}>{s.totalSeluruh}</th>
                                    <th className={`${thCls} text-right`}>{s.angsuran}</th>
                                    <th className={`${thCls} text-right`}>{s.sisaPiutang}</th>
                                    <th className={thCls}>{s.status}</th>
                                    {bolehLunasi ? <th className={`${thCls} text-right`}>{s.aksi}</th> : null}
                                </tr>
                            </thead>
                            <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                                {piutangs.data.map((p) => (
                                    <tr
                                        key={p.id}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-3 py-3 whitespace-nowrap">
                                            {p.nomor}
                                            <span className="block text-xs text-stone-500">{p.tanggal}</span>
                                        </td>
                                        <td className="px-3 py-3">
                                            {p.nama_pasien ?? '—'}
                                            {p.no_rm ? (
                                                <span className="block text-xs text-stone-500">{p.no_rm}</span>
                                            ) : null}
                                        </td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">{rupiah(p.total)}</td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">{rupiah(p.terbayar)}</td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">
                                            {rupiah(p.total - p.terbayar)}
                                        </td>
                                        <td className="px-3 py-3">
                                            <LencanaStatus status={p.status} />
                                        </td>
                                        {bolehLunasi ? (
                                            <td className="px-3 py-3">
                                                {p.status === 'terbuka' ? (
                                                    <span className="flex items-center justify-end gap-1.5">
                                                        <input
                                                            type="number"
                                                            min={0}
                                                            step="any"
                                                            value={angsuran[p.id] ?? ''}
                                                            onChange={(e) =>
                                                                setAngsuran((lama) => ({
                                                                    ...lama,
                                                                    [p.id]: e.target.value,
                                                                }))
                                                            }
                                                            placeholder={s.nominal}
                                                            aria-label={s.angsuran}
                                                            className={`${inputCls} w-28`}
                                                        />
                                                        <button
                                                            type="button"
                                                            className={btnSecondary}
                                                            disabled={!angsuran[p.id]}
                                                            onClick={() =>
                                                                router.post(
                                                                    `/dana/piutang/${p.id}/angsur`,
                                                                    { nominal: Number(angsuran[p.id]) },
                                                                    { preserveScroll: true },
                                                                )
                                                            }
                                                        >
                                                            {s.angsuran}
                                                        </button>
                                                        {p.terbayar === 0 ? (
                                                            <button
                                                                type="button"
                                                                className={btnDanger}
                                                                onClick={() =>
                                                                    router.post(
                                                                        `/dana/piutang/${p.id}/batal`,
                                                                        {},
                                                                        { preserveScroll: true },
                                                                    )
                                                                }
                                                            >
                                                                {s.batal}
                                                            </button>
                                                        ) : null}
                                                    </span>
                                                ) : (
                                                    '—'
                                                )}
                                            </td>
                                        ) : null}
                                    </tr>
                                ))}
                                {piutangs.data.length === 0 ? (
                                    <tr>
                                        <td
                                            colSpan={bolehLunasi ? 7 : 6}
                                            className="px-4 py-10 text-center text-stone-500"
                                        >
                                            {s.belumAdaData}
                                        </td>
                                    </tr>
                                ) : null}
                            </tbody>
                        </table>
                    </div>
                </Panel>

                <Panel judul={s.depositPasien}>
                    {bolehDeposit ? (
                        <div className="grid gap-4 border-b border-stone-100 px-4 py-4 lg:grid-cols-2 dark:border-stone-800">
                            <Form action="/dana/deposit/setor" method="post">
                                {({ errors, processing }) => (
                                    <div className="grid gap-3 sm:grid-cols-3">
                                        <div>
                                            {pilihanPasien('pasien_id')}
                                            {errors.pasien_id ? (
                                                <p className="mt-1 text-xs text-red-700">{errors.pasien_id}</p>
                                            ) : null}
                                        </div>
                                        <Field label={s.nominal} error={errors.nominal}>
                                            <input
                                                name="nominal"
                                                type="number"
                                                min={0}
                                                step="any"
                                                required
                                                className={inputCls}
                                            />
                                        </Field>
                                        <div className="flex items-end">
                                            <button type="submit" className={btnPrimary} disabled={processing}>
                                                {s.setorDeposit}
                                            </button>
                                        </div>
                                    </div>
                                )}
                            </Form>
                            <Form action="/dana/deposit/tarik" method="post">
                                {({ errors, processing }) => (
                                    <div className="grid gap-3 sm:grid-cols-3">
                                        <div>
                                            {pilihanPasien('pasien_id')}
                                            {errors.pasien_id ? (
                                                <p className="mt-1 text-xs text-red-700">{errors.pasien_id}</p>
                                            ) : null}
                                        </div>
                                        <Field label={s.nominal} error={errors.nominal}>
                                            <input
                                                name="nominal"
                                                type="number"
                                                min={0}
                                                step="any"
                                                required
                                                className={inputCls}
                                            />
                                        </Field>
                                        <div className="flex items-end">
                                            <button type="submit" className={btnSecondary} disabled={processing}>
                                                {s.tarikDeposit}
                                            </button>
                                        </div>
                                    </div>
                                )}
                            </Form>
                            {props.tagihansTerkunci.map((t) => (
                                <Form
                                    key={t.id}
                                    action={`/dana/deposit/bayar-tagihan/${t.id}`}
                                    method="post"
                                    className="flex flex-wrap items-end gap-2 rounded-md border border-stone-200 px-3 py-3 dark:border-stone-700"
                                >
                                    {({ errors, processing }) => (
                                        <>
                                            <span className="text-sm font-medium">
                                                {t.nomor} · {rupiah(Number(t.total) || 0)}
                                            </span>
                                            <div className="w-44">{pilihanPasien('pasien_id')}</div>
                                            <div className="w-36">
                                                <Field label={s.nominal} error={errors.nominal}>
                                                    <input
                                                        name="nominal"
                                                        type="number"
                                                        min={0}
                                                        step="any"
                                                        required
                                                        className={inputCls}
                                                    />
                                                </Field>
                                            </div>
                                            <button type="submit" className={btnSecondary} disabled={processing}>
                                                {s.bayarPakaiDeposit}
                                            </button>
                                        </>
                                    )}
                                </Form>
                            ))}
                        </div>
                    ) : null}
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className={thCls}>{s.tanggal}</th>
                                    <th className={thCls}>{s.nomor}</th>
                                    <th className={thCls}>{s.pasien}</th>
                                    <th className={thCls}>{s.jenis}</th>
                                    <th className={`${thCls} text-right`}>{s.nominal}</th>
                                    <th className={`${thCls} text-right`}>{s.saldo}</th>
                                    <th className={thCls}>{s.catatan}</th>
                                </tr>
                            </thead>
                            <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                                {deposits.data.map((d) => (
                                    <tr
                                        key={d.id}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-3 py-3 whitespace-nowrap">{d.tanggal}</td>
                                        <td className="px-3 py-3 whitespace-nowrap">{d.nomor}</td>
                                        <td className="px-3 py-3">{d.nama_pasien ?? '—'}</td>
                                        <td className="px-3 py-3">{d.jenis}</td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">{rupiah(d.nominal)}</td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">{rupiah(d.saldo)}</td>
                                        <td className="px-3 py-3">{d.referensi ?? '—'}</td>
                                    </tr>
                                ))}
                                {deposits.data.length === 0 ? (
                                    <tr>
                                        <td colSpan={7} className="px-4 py-10 text-center text-stone-500">
                                            {s.belumAdaData}
                                        </td>
                                    </tr>
                                ) : null}
                            </tbody>
                        </table>
                    </div>
                </Panel>

                <Panel judul={s.virtualAccount}>
                    {bolehVa ? (
                        <Form
                            action="/dana/va/terbit"
                            method="post"
                            className="border-b border-stone-100 px-4 py-4 dark:border-stone-800"
                        >
                            {({ errors, processing }) => (
                                <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-6">
                                    <Field label={s.tagihanPasien} error={errors.pembayaran_tagihan_id}>
                                        <select
                                            name="pembayaran_tagihan_id"
                                            required
                                            defaultValue=""
                                            className={inputCls}
                                        >
                                            <option value="">{s.pilih}</option>
                                            {props.tagihansTerkunci.map((t) => (
                                                <option key={t.id} value={t.id}>
                                                    {t.nomor}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                    <Field label={s.akunVa} error={errors.akun}>
                                        <input name="akun" required className={inputCls} />
                                    </Field>
                                    <Field label={s.subAkunVa} error={errors.sub_akun}>
                                        <input name="sub_akun" className={inputCls} />
                                    </Field>
                                    <Field label={s.bankDaftar} error={errors.bank}>
                                        <input name="bank" className={inputCls} />
                                    </Field>
                                    <Field label={s.berakhirPada} error={errors.berakhir_pada}>
                                        <input name="berakhir_pada" type="date" className={inputCls} />
                                    </Field>
                                    <div className="flex items-end">
                                        <button type="submit" className={btnPrimary} disabled={processing}>
                                            {processing ? s.memproses : s.terbitVa}
                                        </button>
                                    </div>
                                </div>
                            )}
                        </Form>
                    ) : null}
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                <tr>
                                    <th className={thCls}>{s.nomor}</th>
                                    <th className={thCls}>{s.akunVa}</th>
                                    <th className={thCls}>{s.tagihanPasien}</th>
                                    <th className={`${thCls} text-right`}>{s.nominal}</th>
                                    <th className={thCls}>{s.status}</th>
                                    <th className={thCls}>{s.berakhirPada}</th>
                                    {bolehVa ? <th className={`${thCls} text-right`}>{s.aksi}</th> : null}
                                </tr>
                            </thead>
                            <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                                {va.data.map((v) => (
                                    <tr
                                        key={v.id}
                                        className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                    >
                                        <td className="px-3 py-3 whitespace-nowrap">{v.nomor}</td>
                                        <td className="px-3 py-3 whitespace-nowrap">
                                            {v.akun}
                                            {v.bank ? (
                                                <span className="block text-xs text-stone-500">{v.bank}</span>
                                            ) : null}
                                        </td>
                                        <td className="px-3 py-3">{v.nomor_tagihan ?? '—'}</td>
                                        <td className="px-3 py-3 text-right whitespace-nowrap">{rupiah(v.nominal)}</td>
                                        <td className="px-3 py-3">
                                            <LencanaStatus status={v.status} />
                                            {v.dibayar_pada ? (
                                                <span className="block text-xs text-stone-500">
                                                    {s.dibayarPada}: {v.dibayar_pada}
                                                </span>
                                            ) : null}
                                        </td>
                                        <td className="px-3 py-3 whitespace-nowrap">{v.berakhir_pada ?? '—'}</td>
                                        {bolehVa ? (
                                            <td className="px-3 py-3">
                                                {v.status === 'terbit' ? (
                                                    <span className="flex items-center justify-end gap-1.5">
                                                        <input
                                                            type="number"
                                                            min={0}
                                                            step="any"
                                                            value={bayarVa[v.id] ?? ''}
                                                            onChange={(e) =>
                                                                setBayarVa((lama) => ({
                                                                    ...lama,
                                                                    [v.id]: e.target.value,
                                                                }))
                                                            }
                                                            placeholder={String(v.nominal)}
                                                            aria-label={s.nominal}
                                                            className={`${inputCls} w-28`}
                                                        />
                                                        <button
                                                            type="button"
                                                            className={btnSecondary}
                                                            onClick={() =>
                                                                router.post(
                                                                    `/dana/va/${v.id}/terbayar`,
                                                                    bayarVa[v.id]
                                                                        ? { nominal: Number(bayarVa[v.id]) }
                                                                        : {},
                                                                    { preserveScroll: true },
                                                                )
                                                            }
                                                        >
                                                            {s.selesai}
                                                        </button>
                                                        <button
                                                            type="button"
                                                            className={btnSecondary}
                                                            onClick={() =>
                                                                router.post(
                                                                    `/dana/va/${v.id}/kadaluwarsa`,
                                                                    {},
                                                                    { preserveScroll: true },
                                                                )
                                                            }
                                                        >
                                                            {s.kadaluarsa}
                                                        </button>
                                                        <button
                                                            type="button"
                                                            className={btnDanger}
                                                            onClick={() =>
                                                                router.post(
                                                                    `/dana/va/${v.id}/batal`,
                                                                    {},
                                                                    { preserveScroll: true },
                                                                )
                                                            }
                                                        >
                                                            {s.batal}
                                                        </button>
                                                    </span>
                                                ) : (
                                                    '—'
                                                )}
                                            </td>
                                        ) : null}
                                    </tr>
                                ))}
                                {va.data.length === 0 ? (
                                    <tr>
                                        <td colSpan={bolehVa ? 7 : 6} className="px-4 py-10 text-center text-stone-500">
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
