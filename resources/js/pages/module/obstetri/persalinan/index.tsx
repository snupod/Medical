import { usePage } from '@inertiajs/react';
import { Fragment, useState } from 'react';

import { kamus } from '../../../../bahasa';
import { Field, Flash, inputCls } from '../../../../components/Controls';
import { PanelObstetri } from '../../../../components/PanelDomain';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface PendaftaranPilihan {
    id: number;
    nomor_register: string;
    pasien: { id: number; nama: string; no_rm: string } | null;
}

interface BarisPeriksa extends Record<string, unknown> {
    id: number;
}

interface BarisPersalinan extends Record<string, unknown> {
    id: number;
}

interface BarisKelahiran extends Record<string, unknown> {
    id: number;
}

interface Props {
    periksas: BarisPeriksa[];
    persalinans: BarisPersalinan[];
    pendaftarans: PendaftaranPilihan[];
}

function teks(v: unknown): string {
    if (v == null || v === '') return '—';
    if (typeof v === 'string' || typeof v === 'number' || typeof v === 'boolean') return String(v);
    if (typeof v === 'object') {
        const o = v as Record<string, unknown>;
        const nama = o['nama'] ?? o['name'];
        if (typeof nama === 'string' && nama) return nama;
        if (typeof o['id'] === 'number') return `#${o['id']}`;
    }
    return '—';
}

function tanggalTeks(baris: Record<string, unknown>, kunciUtama: string): string {
    const v = baris[kunciUtama] ?? baris['created_at'] ?? baris['tanggal_mulai'];
    return typeof v === 'string' && v ? v.replace('T', ' ').slice(0, 16) : teks(v);
}

function kelahiranDari(p: BarisPersalinan): BarisKelahiran[] {
    const a = p['kelahirans'] ?? p['kelahiran'];
    return Array.isArray(a) ? (a as BarisKelahiran[]) : [];
}

export default function Persalinan(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];

    const [pendaftaranId, setPendaftaranId] = useState('');
    const pendaftaranAngka = pendaftaranId ? Number(pendaftaranId) : null;

    const labelCara = (c: string): string => {
        switch (c) {
            case 'forseps':
                return s.caraForseps;
            case 'vacuum':
                return s.caraVacuum;
            case 'sectio_caesarea':
                return s.caraSectio;
            default:
                return c === 'spontan' ? s.caraSpontan : c;
        }
    };

    const labelKelamin = (v: unknown): string => {
        const k = teks(v);
        if (k === 'L') return s.lakiLaki;
        if (k === 'P') return s.perempuan;
        return k;
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';
    const thKecil =
        'px-2 py-2 text-left text-[11px] font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />

            <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                <i className="fa-solid fa-baby text-teal-600" aria-hidden="true" />
                {s.persalinan}
            </h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <Field label={s.pendaftaran}>
                    <select
                        value={pendaftaranId}
                        onChange={(e) => setPendaftaranId(e.target.value)}
                        className={inputCls}
                    >
                        <option value="">{s.pilih}</option>
                        {props.pendaftarans.map((p) => (
                            <option key={p.id} value={p.id}>
                                {p.nomor_register} · {p.pasien?.nama ?? '—'} ({p.pasien?.no_rm ?? '—'})
                            </option>
                        ))}
                    </select>
                </Field>
            </section>

            <div className="mt-4">
                <PanelObstetri pendaftaranId={pendaftaranAngka} />
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <h2 className="text-sm font-semibold">{s.pemeriksaanKehamilan}</h2>
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[20%]" />
                        <col className="w-[18%]" />
                        <col className="w-[24%]" />
                        <col className="w-[38%]" />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.tanggal}</th>
                            <th className={th}>{s.usiaGestasiMinggu}</th>
                            <th className={th}>{s.metodeRencanaLahir}</th>
                            <th className={th}>{s.catatan}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.periksas.map((p) => (
                            <tr
                                key={p.id}
                                className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                            >
                                <td className="px-3 py-3 whitespace-nowrap">{tanggalTeks(p, 'created_at')}</td>
                                <td className="px-3 py-3 break-words">{teks(p['usia_gestasi_minggu'])}</td>
                                <td className="px-3 py-3 break-words">{teks(p['metode_rencana_lahir'])}</td>
                                <td className="px-3 py-3 break-words">{teks(p['catatan'])}</td>
                            </tr>
                        ))}
                        {props.periksas.length === 0 ? (
                            <tr>
                                <td colSpan={4} className="px-4 py-10 text-center text-stone-500">
                                    {s.belumAdaData}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <h2 className="text-sm font-semibold">{s.persalinan}</h2>
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[26%]" />
                        <col className="w-[24%]" />
                        <col className="w-[20%]" />
                        <col className="w-[30%]" />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.tanggalPersalinan}</th>
                            <th className={th}>{s.caraPersalinan}</th>
                            <th className={th}>{s.umurGestasi}</th>
                            <th className={th}>{s.kelahiran}</th>
                        </tr>
                    </thead>
                    <tbody>
                        {props.persalinans.map((p) => {
                            const lahirs = kelahiranDari(p);
                            return (
                                <Fragment key={p.id}>
                                    <tr className="border-b border-stone-100 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70">
                                        <td className="px-3 py-3 whitespace-nowrap">
                                            {tanggalTeks(p, 'tanggal_persalinan')}
                                        </td>
                                        <td className="px-3 py-3 break-words">{labelCara(teks(p['cara']))}</td>
                                        <td className="px-3 py-3 break-words">{teks(p['umur_gestasi_minggu'])}</td>
                                        <td className="px-3 py-3 text-xs text-stone-500 break-words">
                                            {lahirs.length} {s.kelahiran}
                                        </td>
                                    </tr>
                                    <tr
                                        key={`${p.id}-lahir`}
                                        className="border-b border-stone-100 dark:border-stone-800"
                                    >
                                        <td colSpan={4} className="bg-stone-50/60 px-3 py-3 dark:bg-stone-800/40">
                                            {lahirs.length === 0 ? (
                                                <p className="text-xs text-stone-500">{s.belumAdaData}</p>
                                            ) : (
                                                <table className="w-full table-fixed text-left text-xs">
                                                    <colgroup>
                                                        <col className="w-[34%]" />
                                                        <col className="w-[22%]" />
                                                        <col className="w-[22%]" />
                                                        <col className="w-[22%]" />
                                                    </colgroup>
                                                    <thead>
                                                        <tr>
                                                            <th className={thKecil}>{s.namaBayi}</th>
                                                            <th className={thKecil}>{s.jenisKelaminBayi}</th>
                                                            <th className={thKecil}>{s.beratGram}</th>
                                                            <th className={thKecil}>{s.panjangCm}</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {lahirs.map((k, i) => (
                                                            <tr
                                                                key={typeof k.id === 'number' ? k.id : `${p.id}-${i}`}
                                                                className="border-t border-stone-100 dark:border-stone-800"
                                                            >
                                                                <td className="px-2 py-2 font-medium break-words">
                                                                    {teks(k['nama_bayi'])}
                                                                </td>
                                                                <td className="px-2 py-2 break-words">
                                                                    {labelKelamin(k['jenis_kelamin'])}
                                                                </td>
                                                                <td className="px-2 py-2 break-words">
                                                                    {teks(k['berat_gram'])}
                                                                </td>
                                                                <td className="px-2 py-2 break-words">
                                                                    {teks(k['panjang_cm'])}
                                                                </td>
                                                            </tr>
                                                        ))}
                                                    </tbody>
                                                </table>
                                            )}
                                        </td>
                                    </tr>
                                </Fragment>
                            );
                        })}
                        {props.persalinans.length === 0 ? (
                            <tr>
                                <td colSpan={4} className="px-4 py-10 text-center text-stone-500">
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
