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

interface PersalinanBaris {
    id: number;
    pendaftaran_id: number;
    nama_pasien: string;
    nomor_register: string;
    cara: string;
    tanggal_persalinan: string;
    umur_gestasi_minggu: number | null;
    penyulit_maternal: string | null;
    penyulit_neonatal: string | null;
    jumlah_bayi: number;
}

interface Props {
    persalinans: PersalinanBaris[];
    kunjungan: KunjunganPilihan[];
}

export default function Persalinan(props: Props) {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const locale = tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';

    const [kunjunganId, setKunjunganId] = useState('');
    const [cara, setCara] = useState('spontan');
    const [tanggal, setTanggal] = useState('');
    const [gestasi, setGestasi] = useState('');
    const [penyulitMaternal, setPenyulitMaternal] = useState('');
    const [penyulitNeonatal, setPenyulitNeonatal] = useState('');
    const [mengirim, setMengirim] = useState(false);
    const [galat, setGalat] = useState('');
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    const [persalinanTerpilih, setPersalinanTerpilih] = useState<PersalinanBaris | null>(null);
    const [namaBayi, setNamaBayi] = useState('');
    const [jenisKelamin, setJenisKelamin] = useState('P');
    const [panjangCm, setPanjangCm] = useState('');
    const [beratGram, setBeratGram] = useState('');
    const [astatBayi, setAstatBayi] = useState('');
    const [namaAyah, setNamaAyah] = useState('');
    const [namaIbu, setNamaIbu] = useState('');
    const [galatBayi, setGalatBayi] = useState('');

    const labelCara = (c: string): string => {
        switch (c) {
            case 'forseps':
                return s.caraForseps;
            case 'vacuum':
                return s.caraVacuum;
            case 'sectio_caesarea':
                return s.caraSectio;
            default:
                return s.caraSpontan;
        }
    };

    const simpanPersalinan = async () => {
        setGalat('');
        if (!kunjunganId || !tanggal) {
            setGalat(s.lengkapiField);
            return;
        }
        setMengirim(true);
        try {
            const balasan = await kirimJson<{ message?: string }>('/pelayanan/obstetri/persalinan', {
                pendaftaran_id: Number(kunjunganId),
                cara,
                tanggal_persalinan: `${tanggal.replace('T', ' ')}${tanggal.length === 16 ? ':00' : ''}`,
                umur_gestasi_minggu: gestasi === '' ? undefined : Number(gestasi),
                penyulit_maternal: penyulitMaternal || undefined,
                penyulit_neonatal: penyulitNeonatal || undefined,
            });
            setToast({ pesan: balasan.message ?? s.tersimpan, kunci: Date.now() });
            setGestasi('');
            setPenyulitMaternal('');
            setPenyulitNeonatal('');
            router.reload();
        } catch (e) {
            setGalat(e instanceof GalatApi ? e.message : s.galatMuat);
        } finally {
            setMengirim(false);
        }
    };

    const simpanKelahiran = async () => {
        setGalatBayi('');
        if (!persalinanTerpilih || !namaBayi) {
            setGalatBayi(s.lengkapiField);
            return;
        }
        try {
            const balasan = await kirimJson<{ message?: string }>('/pelayanan/obstetri/kelahiran', {
                persalinan_id: persalinanTerpilih.id,
                nama_bayi: namaBayi,
                jenis_kelamin: jenisKelamin,
                panjang_cm: panjangCm === '' ? undefined : Number(panjangCm),
                berat_gram: beratGram === '' ? undefined : Number(beratGram),
                astat_bayi: astatBayi || undefined,
                nama_ayah: namaAyah || undefined,
                nama_ibu: namaIbu || undefined,
            });
            setToast({ pesan: balasan.message ?? s.tersimpan, kunci: Date.now() });
            setPersalinanTerpilih(null);
            setNamaBayi('');
            setPanjangCm('');
            setBeratGram('');
            setAstatBayi('');
            setNamaAyah('');
            setNamaIbu('');
            router.reload();
        } catch (e) {
            setGalatBayi(e instanceof GalatApi ? e.message : s.galatMuat);
        }
    };

    const formatTanggal = (nilai: string): string => {
        const t = new Date(nilai.replace(' ', 'T'));
        return Number.isNaN(t.getTime())
            ? nilai
            : t.toLocaleString(locale, {
                  day: 'numeric',
                  month: 'long',
                  year: 'numeric',
                  hour: '2-digit',
                  minute: '2-digit',
              });
    };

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
                <i className="fa-solid fa-baby text-teal-600" aria-hidden="true" />
                {s.persalinan}
            </h1>

            <section className="mt-4 rounded-lg border border-stone-200 bg-white p-5 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <div className="sm:col-span-2">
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
                    <Field label={s.caraPersalinan}>
                        <select value={cara} onChange={(e) => setCara(e.target.value)} className={inputCls}>
                            <option value="spontan">{s.caraSpontan}</option>
                            <option value="forseps">{s.caraForseps}</option>
                            <option value="vacuum">{s.caraVacuum}</option>
                            <option value="sectio_caesarea">{s.caraSectio}</option>
                        </select>
                    </Field>
                    <Field label={s.tanggalPersalinan}>
                        <input
                            type="datetime-local"
                            value={tanggal}
                            onChange={(e) => setTanggal(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.umurGestasi}>
                        <input
                            type="number"
                            min={20}
                            max={42}
                            value={gestasi}
                            onChange={(e) => setGestasi(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.penyulitMaternal}>
                        <input
                            value={penyulitMaternal}
                            onChange={(e) => setPenyulitMaternal(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.penyulitNeonatal}>
                        <input
                            value={penyulitNeonatal}
                            onChange={(e) => setPenyulitNeonatal(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                </div>

                {galat ? (
                    <p className="mt-4 flex items-center gap-2 rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
                        <i className="fa-solid fa-triangle-exclamation" aria-hidden="true" />
                        {galat}
                    </p>
                ) : null}

                <div className="mt-5 flex justify-end">
                    <button
                        type="button"
                        className={btnPrimary}
                        disabled={mengirim}
                        onClick={() => void simpanPersalinan()}
                    >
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
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.caraPersalinan}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.tanggalPersalinan}
                            </th>
                            <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.kelahiran}
                            </th>
                            <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                {s.aksi}
                            </th>
                        </tr>
                    </thead>
                    <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                        {props.persalinans.map((p) => (
                            <tr key={p.id} className="border-b border-stone-100 last:border-0 dark:border-stone-800">
                                <td className="px-4 py-3">
                                    <p className="font-medium whitespace-nowrap">{p.nama_pasien || '—'}</p>
                                    <p className="font-mono text-xs text-stone-500">{p.nomor_register}</p>
                                </td>
                                <td className="px-4 py-3 whitespace-nowrap">{labelCara(p.cara)}</td>
                                <td className="px-4 py-3 whitespace-nowrap">{formatTanggal(p.tanggal_persalinan)}</td>
                                <td className="px-4 py-3 text-center">
                                    <span className="inline-flex items-center gap-1.5 rounded-full bg-teal-50 px-2.5 py-1 text-xs font-medium text-teal-700 dark:bg-teal-950/40 dark:text-teal-300">
                                        <i className="fa-solid fa-baby" aria-hidden="true" />
                                        {p.jumlah_bayi}
                                    </span>
                                </td>
                                <td className="px-4 py-3 text-right whitespace-nowrap">
                                    <button
                                        type="button"
                                        className={btnSecondary}
                                        onClick={() => {
                                            setPersalinanTerpilih(p);
                                            setGalatBayi('');
                                        }}
                                    >
                                        <i className="fa-solid fa-plus" aria-hidden="true" />
                                        {s.catatKelahiran}
                                    </button>
                                </td>
                            </tr>
                        ))}
                        {props.persalinans.length === 0 ? (
                            <tr>
                                <td colSpan={5} className="px-4 py-10 text-center text-stone-500">
                                    {s.kosong}
                                </td>
                            </tr>
                        ) : null}
                    </tbody>
                </table>
            </section>

            {persalinanTerpilih ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setPersalinanTerpilih(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.catatKelahiran}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-lg flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">
                                {s.catatKelahiran} — {persalinanTerpilih.nama_pasien}
                            </h2>
                            <button
                                type="button"
                                onClick={() => setPersalinanTerpilih(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">
                            <div className="grid gap-4 sm:grid-cols-2">
                                <div className="sm:col-span-2">
                                    <Field label={s.namaBayi}>
                                        <input
                                            value={namaBayi}
                                            onChange={(e) => setNamaBayi(e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                </div>
                                <Field label={s.jenisKelamin}>
                                    <select
                                        value={jenisKelamin}
                                        onChange={(e) => setJenisKelamin(e.target.value)}
                                        className={inputCls}
                                    >
                                        <option value="P">{s.perempuan}</option>
                                        <option value="L">{s.lakiLaki}</option>
                                    </select>
                                </Field>
                                <Field label={s.astatBayi}>
                                    <input
                                        value={astatBayi}
                                        onChange={(e) => setAstatBayi(e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.panjangCm}>
                                    <input
                                        type="number"
                                        value={panjangCm}
                                        onChange={(e) => setPanjangCm(e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.beratGram}>
                                    <input
                                        type="number"
                                        value={beratGram}
                                        onChange={(e) => setBeratGram(e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.namaIbu}>
                                    <input
                                        value={namaIbu}
                                        onChange={(e) => setNamaIbu(e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.namaAyah}>
                                    <input
                                        value={namaAyah}
                                        onChange={(e) => setNamaAyah(e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                            </div>
                            {galatBayi ? (
                                <p className="mt-4 flex items-center gap-2 rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
                                    <i className="fa-solid fa-triangle-exclamation" aria-hidden="true" />
                                    {galatBayi}
                                </p>
                            ) : null}
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnPrimary} onClick={() => void simpanKelahiran()}>
                                {s.simpan}
                            </button>
                            <button type="button" className={btnSecondary} onClick={() => setPersalinanTerpilih(null)}>
                                {s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}
