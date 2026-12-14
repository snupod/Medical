import { usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../../bahasa';
import { Field, Flash, inputCls } from '../../../../components/Controls';
import { PanelTriase } from '../../../../components/PanelDomain';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface PendaftaranPilihan {
    id: number;
    nomor_register: string;
    pasien: { id: number; nama: string; no_rm: string } | null;
}

interface BarisTriase extends Record<string, unknown> {
    id: number;
}

interface Props {
    daftar: BarisTriase[];
    pendaftarans: PendaftaranPilihan[];
}

function teks(v: unknown): string {
    if (v == null || v === '') return '—';
    if (typeof v === 'string' || typeof v === 'number' || typeof v === 'boolean') return String(v);
    return '—';
}

function tanggalTeks(baris: Record<string, unknown>): string {
    const v = baris['created_at'] ?? baris['tanggal'];
    return typeof v === 'string' && v ? v.replace('T', ' ').slice(0, 16) : teks(v);
}

const WARNA_TINGKAT: Record<string, string> = {
    resusitasi: 'bg-red-700 text-white',
    emergency: 'bg-red-500 text-white',
    urgent: 'bg-amber-500 text-white',
    less_urgent: 'bg-yellow-400 text-stone-800',
    non_urgent: 'bg-emerald-600 text-white',
    doa: 'bg-stone-700 text-white',
};

export default function Triase(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];

    const [pendaftaranId, setPendaftaranId] = useState('');
    const pendaftaranAngka = pendaftaranId ? Number(pendaftaranId) : null;

    const labelTingkat = (t: string): string => {
        switch (t) {
            case 'resusitasi':
                return s.tingkatResusitasi;
            case 'emergency':
                return s.tingkatEmergency;
            case 'urgent':
                return s.tingkatUrgent;
            case 'less_urgent':
                return s.tingkatLessUrgent;
            case 'non_urgent':
                return s.tingkatNonUrgent;
            case 'doa':
                return s.tingkatDoa;
            default:
                return t;
        }
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <Flash />

            <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                <i className="fa-solid fa-kit-medical text-teal-600" aria-hidden="true" />
                {s.triase}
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
                <PanelTriase pendaftaranId={pendaftaranAngka} />
            </div>

            <section className="mt-4 overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                    <h2 className="text-sm font-semibold">{s.panelTriase}</h2>
                </div>
                <table className="w-full table-fixed text-left text-sm">
                    <colgroup>
                        <col className="w-[18%]" />
                        <col className="w-[12%]" />
                        <col className="w-[18%]" />
                        <col className="w-[10%]" />
                        <col className="w-[20%]" />
                        <col className="w-[22%]" />
                    </colgroup>
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className={th}>{s.tanggal}</th>
                            <th className={th}>{s.pasienId}</th>
                            <th className={th}>{s.tingkatTriase}</th>
                            <th className={`${th} text-center`}>{s.gcs}</th>
                            <th className={th}>{s.kesadaran}</th>
                            <th className={th}>{s.hasilFinal}</th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.daftar.map((t) => {
                            const tingkat = teks(t['tingkat']);
                            const final = Boolean(t['final'] ?? t['final_hasil']);
                            return (
                                <tr
                                    key={t.id}
                                    className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-3 py-3 whitespace-nowrap">{tanggalTeks(t)}</td>
                                    <td className="px-3 py-3 break-words">{teks(t['pasien_id'])}</td>
                                    <td className="px-3 py-3">
                                        {tingkat === '—' ? (
                                            '—'
                                        ) : (
                                            <span
                                                className={`inline-flex items-center rounded-full px-2.5 py-1 text-xs font-bold whitespace-nowrap ${WARNA_TINGKAT[tingkat] ?? 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'}`}
                                            >
                                                {labelTingkat(tingkat)}
                                            </span>
                                        )}
                                    </td>
                                    <td className="px-3 py-3 text-center font-mono">{teks(t['gcs'])}</td>
                                    <td className="px-3 py-3 break-words">{teks(t['kesadaran'])}</td>
                                    <td className="px-3 py-3">
                                        <span
                                            className={`inline-flex rounded-full px-2 py-0.5 text-[11px] font-medium whitespace-nowrap ${
                                                final
                                                    ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200'
                                                    : 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200'
                                            }`}
                                        >
                                            {final ? s.sudahFinal : s.stProses}
                                        </span>
                                    </td>
                                </tr>
                            );
                        })}
                        {props.daftar.length === 0 ? (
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
