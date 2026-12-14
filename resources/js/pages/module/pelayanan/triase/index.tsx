import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { GalatApi, kirimJson } from '../../../../api';
import { kamus } from '../../../../bahasa';
import { btnPrimary, btnSecondary, Field, Flash, inputCls, ToastLokal } from '../../../../components/Controls';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

interface KunjunganPilihan {
    id: number;
    nomor_register: string;
    nomor_rm: string;
    nama: string;
    perawatan: string | null;
}

interface TriaseBaris {
    id: number;
    pendaftaran_id: number | null;
    pasien_id: number | null;
    gcs: number | null;
    kesadaran: string | null;
    tingkat: string | null;
    alasan_tingkat: string | null;
    final: boolean;
    nama_pasien?: string;
    nomor_register?: string;
}

interface Props {
    daftar: TriaseBaris[];
    kunjungan: KunjunganPilihan[];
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
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];

    const [kunjunganId, setKunjunganId] = useState('');
    const [gcsMata, setGcsMata] = useState('');
    const [gcsVerbal, setGcsVerbal] = useState('');
    const [gcsMotorik, setGcsMotorik] = useState('');
    const [sistolik, setSistolik] = useState('');
    const [diastolik, setDiastolik] = useState('');
    const [frekNafas, setFrekNafas] = useState('');
    const [frekNadi, setFrekNadi] = useState('');
    const [suhu, setSuhu] = useState('');
    const [saturasi, setSaturasi] = useState('');
    const [skalaNyeri, setSkalaNyeri] = useState('');
    const [tingkat, setTingkat] = useState('');
    const [alasan, setAlasan] = useState('');
    const [finalHasil, setFinalHasil] = useState(false);
    const [mengirim, setMengirim] = useState(false);
    const [galat, setGalat] = useState('');
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    const labelTingkat = (t: string | null): string => {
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
                return t ?? '—';
        }
    };

    const angka = (v: string) => (v === '' ? undefined : Number(v));

    const simpan = async () => {
        setGalat('');
        if (!kunjunganId || !tingkat) {
            setGalat(s.lengkapiField);
            return;
        }
        setMengirim(true);
        try {
            const balasan = await kirimJson<{ message?: string }>('/pelayanan/triase', {
                pendaftaran_id: Number(kunjunganId),
                gcs_mata: angka(gcsMata),
                gcs_verbal: angka(gcsVerbal),
                gcs_motorik: angka(gcsMotorik),
                sistolik: angka(sistolik),
                diastolik: angka(diastolik),
                frek_nafas: angka(frekNafas),
                frek_nadi: angka(frekNadi),
                suhu: angka(suhu),
                saturasi: angka(saturasi),
                skala_nyeri: angka(skalaNyeri),
                tingkat,
                alasan_tingkat: alasan || undefined,
                final_hasil: finalHasil,
            });
            setToast({ pesan: balasan.message ?? s.tersimpan, kunci: Date.now() });
            setGcsMata('');
            setGcsVerbal('');
            setGcsMotorik('');
            setSistolik('');
            setDiastolik('');
            setFrekNafas('');
            setFrekNadi('');
            setSuhu('');
            setSaturasi('');
            setSkalaNyeri('');
            setAlasan('');
            setFinalHasil(false);
            router.reload();
        } catch (e) {
            setGalat(e instanceof GalatApi ? e.message : s.galatMuat);
        } finally {
            setMengirim(false);
        }
    };

    const finalkan = async (id: number) => {
        try {
            const balasan = await kirimJson<{ message?: string }>(`/pelayanan/triase/${id}/final`, {});
            setToast({ pesan: balasan.message ?? s.tersimpan, kunci: Date.now() });
            router.reload();
        } catch (e) {
            setGalat(e instanceof GalatApi ? e.message : s.galatMuat);
        }
    };

    const opsiGcs = (maks: number) => (
        <>
            <option value="">—</option>
            {Array.from({ length: maks }, (_, i) => (
                <option key={i + 1} value={i + 1}>
                    {i + 1}
                </option>
            ))}
        </>
    );

    return (
        <AppLayout>
            <Flash />
            {toast ? (
                <ToastLokal
                    pesan={toast.pesan}
                    jenis="sukses"
                    kunci={toast.kunci}
                    labelTutup={s.tutup}
                    onTutup={() => setToast(null)}
                />
            ) : null}

            <h1 className="mt-2 flex items-center gap-2 text-2xl font-bold">
                <i className="fa-solid fa-kit-medical text-teal-600" aria-hidden="true" />
                {s.triase}
            </h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <div className="sm:col-span-2 lg:col-span-4">
                        <Field label={s.kunjungan}>
                            <select
                                value={kunjunganId}
                                onChange={(e) => setKunjunganId(e.target.value)}
                                className={inputCls}
                            >
                                <option value="">—</option>
                                {props.kunjungan.map((k) => (
                                    <option key={k.id} value={k.id}>
                                        {k.nomor_register} · {k.nama} ({k.nomor_rm})
                                    </option>
                                ))}
                            </select>
                        </Field>
                    </div>
                    <Field label="GCS Mata">
                        <select value={gcsMata} onChange={(e) => setGcsMata(e.target.value)} className={inputCls}>
                            {opsiGcs(4)}
                        </select>
                    </Field>
                    <Field label="GCS Verbal">
                        <select value={gcsVerbal} onChange={(e) => setGcsVerbal(e.target.value)} className={inputCls}>
                            {opsiGcs(5)}
                        </select>
                    </Field>
                    <Field label="GCS Motorik">
                        <select value={gcsMotorik} onChange={(e) => setGcsMotorik(e.target.value)} className={inputCls}>
                            {opsiGcs(6)}
                        </select>
                    </Field>
                    <Field label={s.tingkat}>
                        <select value={tingkat} onChange={(e) => setTingkat(e.target.value)} className={inputCls}>
                            <option value="">—</option>
                            <option value="resusitasi">{s.tingkatResusitasi}</option>
                            <option value="emergency">{s.tingkatEmergency}</option>
                            <option value="urgent">{s.tingkatUrgent}</option>
                            <option value="less_urgent">{s.tingkatLessUrgent}</option>
                            <option value="non_urgent">{s.tingkatNonUrgent}</option>
                            <option value="doa">{s.tingkatDoa}</option>
                        </select>
                    </Field>
                </div>

                <h2 className="mt-5 mb-3 flex items-center gap-2 text-sm font-semibold">
                    <i className="fa-solid fa-heart-pulse text-teal-600" aria-hidden="true" />
                    {s.tandaVital}
                </h2>
                <div className="grid gap-4 sm:grid-cols-3 lg:grid-cols-6">
                    <Field label="Sistolik">
                        <input
                            type="number"
                            value={sistolik}
                            onChange={(e) => setSistolik(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label="Diastolik">
                        <input
                            type="number"
                            value={diastolik}
                            onChange={(e) => setDiastolik(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label="Frekuensi Napas">
                        <input
                            type="number"
                            value={frekNafas}
                            onChange={(e) => setFrekNafas(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label="Frekuensi Nadi">
                        <input
                            type="number"
                            value={frekNadi}
                            onChange={(e) => setFrekNadi(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.suhu}>
                        <input
                            type="number"
                            step="0.1"
                            value={suhu}
                            onChange={(e) => setSuhu(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label="Saturasi O₂">
                        <input
                            type="number"
                            value={saturasi}
                            onChange={(e) => setSaturasi(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.skalaNyeri}>
                        <input
                            type="number"
                            min={0}
                            max={10}
                            value={skalaNyeri}
                            onChange={(e) => setSkalaNyeri(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <div className="sm:col-span-2 lg:col-span-3">
                        <Field label={s.alasanTingkat}>
                            <input value={alasan} onChange={(e) => setAlasan(e.target.value)} className={inputCls} />
                        </Field>
                    </div>
                    <label className="flex cursor-pointer items-center gap-2 self-end pb-2 text-sm font-medium">
                        <input
                            type="checkbox"
                            checked={finalHasil}
                            onChange={(e) => setFinalHasil(e.target.checked)}
                            className="size-4 accent-teal-600"
                        />
                        {s.sudahFinal}
                    </label>
                </div>

                {galat ? (
                    <p className="mt-4 flex items-center gap-2 rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
                        <i className="fa-solid fa-triangle-exclamation" aria-hidden="true" />
                        {galat}
                    </p>
                ) : null}

                <div className="mt-5 flex justify-end">
                    <button type="button" className={btnPrimary} disabled={mengirim} onClick={() => void simpan()}>
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </section>

            <section className="mt-4 overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                        <tr>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.pasien}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                GCS
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kesadaran}
                            </th>
                            <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tingkat}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.daftar.map((t) => (
                            <tr key={t.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3">
                                    <p className="font-medium whitespace-nowrap">{t.nama_pasien ?? '—'}</p>
                                    <p className="font-mono text-xs text-stone-500">{t.nomor_register ?? ''}</p>
                                </td>
                                <td className="px-4 py-3 text-center font-mono">{t.gcs ?? '—'}</td>
                                <td className="px-4 py-3">{t.kesadaran ?? '—'}</td>
                                <td className="px-4 py-3 text-center whitespace-nowrap">
                                    <span
                                        className={`inline-flex items-center rounded-full px-2.5 py-1 text-xs font-bold ${WARNA_TINGKAT[t.tingkat ?? ''] ?? 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'}`}
                                    >
                                        {labelTingkat(t.tingkat)}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    {t.final ? (
                                        <span className="inline-flex items-center gap-1.5 rounded-full bg-stone-100 px-2.5 py-1 text-xs font-medium text-stone-600 dark:bg-stone-800 dark:text-stone-300">
                                            <i className="fa-solid fa-lock" aria-hidden="true" />
                                            {s.sudahFinal}
                                        </span>
                                    ) : (
                                        <button
                                            type="button"
                                            className={btnSecondary}
                                            onClick={() => void finalkan(t.id)}
                                        >
                                            <i className="fa-solid fa-flag-checkered" aria-hidden="true" />
                                            {s.finalkan}
                                        </button>
                                    )}
                                </td>
                            </tr>
                        ))}
                        {props.daftar.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>
        </AppLayout>
    );
}
