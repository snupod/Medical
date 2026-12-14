import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { kamus } from '../../../bahasa';
import { btnPrimary, Field, Flash, inputCls } from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface BarisVisum {
    id: number;
    nama: string;
    no_identitas: string | null;
    tanggal: string;
    jenis: string;
    no_surat: string | null;
    hasil: string | null;
    dokter_id: number | null;
    status: string;
}

interface DokterOpsi {
    id: number;
    nama: string;
}

interface Props {
    daftar: BarisVisum[];
    dokters?: DokterOpsi[];
}

export default function Forensik(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const bolehBuat = page.props.auth.permissions.includes('forensik.create');
    const adaDokter = (props.dokters?.length ?? 0) > 0;

    const [nama, setNama] = useState('');
    const [noIdentitas, setNoIdentitas] = useState('');
    const [tanggal, setTanggal] = useState(() => new Date().toISOString().slice(0, 10));
    const [jenis, setJenis] = useState('hidup');
    const [noSurat, setNoSurat] = useState('');
    const [hasil, setHasil] = useState('');
    const [dokterId, setDokterId] = useState('');
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const labelJenis: Record<string, string> = {
        hidup: s.jenisHidup,
        mati: s.jenisMati,
    };

    const simpan = () => {
        setMengirim(true);
        setGalat({});
        router.post(
            '/forensik',
            {
                nama: nama || null,
                no_identitas: noIdentitas || null,
                tanggal,
                jenis,
                no_surat: noSurat || null,
                hasil: hasil || null,
                dokter_id: dokterId === '' ? null : Number(dokterId),
            },
            {
                preserveScroll: true,
                onError: (e) => setGalat(e),
                onFinish: () => setMengirim(false),
            },
        );
    };

    const th = 'px-3 py-3 text-left text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400';

    return (
        <AppLayout>
            <div className="space-y-4">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.judulForensik}</h1>
                </div>
                <Flash />

                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        <Field label={s.nama} error={galat.nama}>
                            <input
                                required
                                maxLength={150}
                                value={nama}
                                onChange={(e) => setNama(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.noIdentitas} error={galat.no_identitas}>
                            <input
                                maxLength={50}
                                value={noIdentitas}
                                onChange={(e) => setNoIdentitas(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.tanggal} error={galat.tanggal}>
                            <input
                                type="date"
                                required
                                value={tanggal}
                                onChange={(e) => setTanggal(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.jenis} error={galat.jenis}>
                            <select value={jenis} onChange={(e) => setJenis(e.target.value)} className={inputCls}>
                                {Object.keys(labelJenis).map((j) => (
                                    <option key={j} value={j}>
                                        {labelJenis[j]}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label={s.noSurat} error={galat.no_surat}>
                            <input
                                maxLength={40}
                                value={noSurat}
                                onChange={(e) => setNoSurat(e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={adaDokter ? s.dokter : s.dokterId} error={galat.dokter_id}>
                            {adaDokter ? (
                                <select
                                    value={dokterId}
                                    onChange={(e) => setDokterId(e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">{s.pilih}</option>
                                    {(props.dokters ?? []).map((d) => (
                                        <option key={d.id} value={d.id}>
                                            {d.nama}
                                        </option>
                                    ))}
                                </select>
                            ) : (
                                <input
                                    type="number"
                                    min={1}
                                    value={dokterId}
                                    onChange={(e) => setDokterId(e.target.value)}
                                    className={inputCls}
                                />
                            )}
                        </Field>
                        <div className="sm:col-span-2 lg:col-span-3">
                            <Field label={s.hasil} error={galat.hasil}>
                                <input value={hasil} onChange={(e) => setHasil(e.target.value)} className={inputCls} />
                            </Field>
                        </div>
                    </div>
                    {bolehBuat ? (
                        <div className="mt-4 flex items-center justify-end">
                            <button type="button" className={btnPrimary} onClick={simpan} disabled={mengirim}>
                                {mengirim ? s.menyimpan : s.simpan}
                            </button>
                        </div>
                    ) : null}
                </section>

                <section className="overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <table className="w-full table-fixed text-left text-sm">
                        <colgroup>
                            <col className="w-[12%]" />
                            <col className="w-[16%]" />
                            <col className="w-[14%]" />
                            <col className="w-[10%]" />
                            <col className="w-[14%]" />
                            <col />
                            <col className="w-[10%]" />
                            <col className="w-[12%]" />
                        </colgroup>
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className={th}>{s.tanggal}</th>
                                <th className={th}>{s.nama}</th>
                                <th className={th}>{s.noIdentitas}</th>
                                <th className={th}>{s.jenis}</th>
                                <th className={th}>{s.noSurat}</th>
                                <th className={th}>{s.hasil}</th>
                                <th className={th}>{s.status}</th>
                                <th className={`${th} text-right`}>{s.aksi}</th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {props.daftar.map((d) => (
                                <tr
                                    key={d.id}
                                    className="border-b border-stone-100 last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-3 py-3 whitespace-nowrap">{d.tanggal.slice(0, 10)}</td>
                                    <td className="px-3 py-3 break-words">{d.nama}</td>
                                    <td className="px-3 py-3 font-mono text-xs break-all">{d.no_identitas || '—'}</td>
                                    <td className="px-3 py-3 break-words">{labelJenis[d.jenis] ?? d.jenis}</td>
                                    <td className="px-3 py-3 font-mono text-xs break-all">{d.no_surat || '—'}</td>
                                    <td className="px-3 py-3 break-words text-stone-600 dark:text-stone-300">
                                        {d.hasil || '—'}
                                    </td>
                                    <td className="px-3 py-3 break-words">{d.status}</td>
                                    <td className="px-3 py-3 text-right">
                                        {bolehBuat && d.status === 'draf' ? (
                                            <button
                                                type="button"
                                                className={btnPrimary}
                                                onClick={() =>
                                                    router.post(`/forensik/${d.id}/final`, {}, { preserveScroll: true })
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
                            {props.daftar.length === 0 ? (
                                <tr>
                                    <td colSpan={8} className="px-4 py-10 text-center text-stone-500">
                                        {s.belumAdaData}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                </section>
            </div>
        </AppLayout>
    );
}
