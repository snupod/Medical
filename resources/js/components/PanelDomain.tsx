import { usePage } from '@inertiajs/react';
import { useCallback, useEffect, useState, type ReactNode } from 'react';

import { ambilJson, GalatApi, kirimJson } from '../api';
import { kamus } from '../bahasa';
import type { SharedProps } from '../types';
import { btnPrimary, btnSecondary, Field, inputCls, ToastLokal } from './Controls';
import { kelasAksiKecil } from './Pelayanan';

type Kamus = (typeof kamus)['id'];

function useKamus(): Kamus {
    return kamus[usePage<SharedProps>().props.tampilan.bahasa];
}

interface Balasan {
    success: boolean;
    message: string;
}

interface BalasanId extends Balasan {
    data: { id: number };
}

function pesanGalat(e: unknown): string {
    return e instanceof GalatApi ? e.message : e instanceof Error ? e.message : 'Permintaan gagal.';
}

function angkaAtauNull(v: string): number | null {
    const t = v.trim();
    return t === '' ? null : Number(t);
}

function teksAtauNull(v: string): string | null {
    const t = v.trim();
    return t === '' ? null : t;
}

function Panel({ judul, children }: { judul: string; children: ReactNode }) {
    return (
        <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
            <h2 className="mb-3 text-sm font-semibold">{judul}</h2>
            {children}
        </section>
    );
}

function TanpaPendaftaran({ judul }: { judul: string }) {
    const s = useKamus();
    return (
        <Panel judul={judul}>
            <p className="text-sm text-stone-500">{s.pendaftaranTidakDitemukan}</p>
        </Panel>
    );
}

function GalatTeks({ pesan }: { pesan: string }) {
    return pesan ? <p className="text-xs font-medium text-red-700">{pesan}</p> : null;
}

function ToastSukses({ toast, onTutup }: { toast: { pesan: string; kunci: number } | null; onTutup: () => void }) {
    const s = useKamus();
    if (!toast) return null;
    return <ToastLokal pesan={toast.pesan} jenis="sukses" kunci={toast.kunci} labelTutup={s.tutup} onTutup={onTutup} />;
}

function InputAngka({
    label,
    nilai,
    ubah,
    langkah,
}: {
    label: string;
    nilai: string;
    ubah: (v: string) => void;
    langkah?: string;
}) {
    return (
        <Field label={label}>
            <input
                type="number"
                step={langkah ?? '1'}
                value={nilai}
                onChange={(e) => ubah(e.target.value)}
                className={inputCls}
            />
        </Field>
    );
}

// ---------------------------------------------------------------------------
// CPPT
// ---------------------------------------------------------------------------

interface CpptEntri {
    id: number;
    status: string;
    subjektif: string | null;
    objektif: string | null;
    asesmen: string | null;
    rencana: string | null;
    oleh?: number | null;
    diverifikasi_oleh: number | null;
    diverifikasi_pada?: string | null;
    mengoreksi_cppt_id: number | null;
    created_at?: string | null;
}

interface IsiCppt {
    subjektif: string;
    objektif: string;
    asesmen: string;
    rencana: string;
}

const CPPT_KOSONG: IsiCppt = { subjektif: '', objektif: '', asesmen: '', rencana: '' };

function BidangCppt({ nilai, ubah }: { nilai: IsiCppt; ubah: (kunci: keyof IsiCppt, v: string) => void }) {
    const s = useKamus();
    const label: Record<keyof IsiCppt, string> = {
        subjektif: s.subjektif,
        objektif: s.objektif,
        asesmen: s.asesmen,
        rencana: s.rencana,
    };
    return (
        <div className="grid gap-4 sm:grid-cols-2">
            {(Object.keys(label) as (keyof IsiCppt)[]).map((kunci) => (
                <Field key={kunci} label={label[kunci]}>
                    <textarea
                        value={nilai[kunci]}
                        onChange={(e) => ubah(kunci, e.target.value)}
                        rows={3}
                        className={inputCls}
                    />
                </Field>
            ))}
        </div>
    );
}

export function PanelCppt({ pendaftaranId }: { pendaftaranId: number | null }) {
    const s = useKamus();
    const [daftar, setDaftar] = useState<CpptEntri[]>([]);
    const [form, setForm] = useState<IsiCppt>(CPPT_KOSONG);
    const [koreksiId, setKoreksiId] = useState<number | null>(null);
    const [koreksiForm, setKoreksiForm] = useState<IsiCppt>(CPPT_KOSONG);
    const [galat, setGalat] = useState('');
    const [mengirim, setMengirim] = useState(false);
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    const muat = useCallback(async () => {
        if (pendaftaranId == null) return;
        try {
            setDaftar(await ambilJson<CpptEntri[]>(`/pelayanan/cppt/linimasa/${pendaftaranId}`));
        } catch (e) {
            setGalat(pesanGalat(e));
        }
    }, [pendaftaranId]);

    useEffect(() => {
        void muat();
    }, [muat]);

    if (pendaftaranId == null) return <TanpaPendaftaran judul={s.panelCppt} />;

    const badan = (isi: IsiCppt) => ({
        pendaftaran_id: pendaftaranId,
        subjektif: teksAtauNull(isi.subjektif),
        objektif: teksAtauNull(isi.objektif),
        asesmen: teksAtauNull(isi.asesmen),
        rencana: teksAtauNull(isi.rencana),
    });

    const jalankan = async (url: string, badanKirim: unknown, sesudah?: () => void) => {
        setMengirim(true);
        setGalat('');
        try {
            const balasan = await kirimJson<Balasan>(url, badanKirim);
            setToast({ pesan: balasan.message, kunci: Date.now() });
            sesudah?.();
            await muat();
        } catch (e) {
            setGalat(pesanGalat(e));
        } finally {
            setMengirim(false);
        }
    };

    const barisTeks = (label: string, nilai: string | null) =>
        nilai ? (
            <p key={label} className="text-sm break-words">
                <span className="font-medium text-stone-500">{label}: </span>
                {nilai}
            </p>
        ) : null;

    return (
        <Panel judul={s.panelCppt}>
            <div className="space-y-3">
                {daftar.map((entri) => (
                    <article
                        key={entri.id}
                        className="rounded-md border border-stone-200 px-3 py-3 dark:border-stone-800"
                    >
                        <p className="mb-1.5 flex flex-wrap items-center gap-2 text-xs text-stone-500">
                            <span className="font-semibold text-stone-700 dark:text-stone-200">#{entri.id}</span>
                            <span>{entri.status}</span>
                            {typeof entri.created_at === 'string' ? <span>{entri.created_at.slice(0, 19)}</span> : null}
                            {entri.mengoreksi_cppt_id != null ? (
                                <span>
                                    {s.koreksi}: #{entri.mengoreksi_cppt_id}
                                </span>
                            ) : null}
                            {entri.diverifikasi_oleh != null ? (
                                <span className="font-medium text-emerald-700 dark:text-emerald-300">
                                    ✓ {s.verifikasi}
                                </span>
                            ) : null}
                        </p>
                        {barisTeks(s.subjektif, entri.subjektif)}
                        {barisTeks(s.objektif, entri.objektif)}
                        {barisTeks(s.asesmen, entri.asesmen)}
                        {barisTeks(s.rencana, entri.rencana)}
                        <div className="mt-2 flex flex-wrap gap-1.5">
                            {entri.status === 'draf' ? (
                                <button
                                    type="button"
                                    className={kelasAksiKecil}
                                    disabled={mengirim}
                                    onClick={() => void jalankan(`/pelayanan/cppt/${entri.id}/final`, {})}
                                >
                                    {s.finalkan}
                                </button>
                            ) : null}
                            {entri.status === 'final' && entri.diverifikasi_oleh == null ? (
                                <button
                                    type="button"
                                    className={kelasAksiKecil}
                                    disabled={mengirim}
                                    onClick={() => void jalankan(`/pelayanan/cppt/${entri.id}/verifikasi`, {})}
                                >
                                    {s.verifikasi}
                                </button>
                            ) : null}
                            {entri.status === 'final' ? (
                                <button
                                    type="button"
                                    className={kelasAksiKecil}
                                    disabled={mengirim}
                                    onClick={() => {
                                        setKoreksiId(entri.id);
                                        setKoreksiForm({
                                            subjektif: entri.subjektif ?? '',
                                            objektif: entri.objektif ?? '',
                                            asesmen: entri.asesmen ?? '',
                                            rencana: entri.rencana ?? '',
                                        });
                                        setGalat('');
                                    }}
                                >
                                    {s.koreksi}
                                </button>
                            ) : null}
                        </div>
                        {koreksiId === entri.id ? (
                            <div className="mt-3 space-y-3 border-t border-stone-100 pt-3 dark:border-stone-800">
                                <BidangCppt
                                    nilai={koreksiForm}
                                    ubah={(k, v) => setKoreksiForm((lama) => ({ ...lama, [k]: v }))}
                                />
                                <div className="flex justify-end gap-2">
                                    <button type="button" className={btnSecondary} onClick={() => setKoreksiId(null)}>
                                        {s.batal}
                                    </button>
                                    <button
                                        type="button"
                                        className={btnPrimary}
                                        disabled={mengirim}
                                        onClick={() =>
                                            void jalankan(
                                                `/pelayanan/cppt/${entri.id}/koreksi`,
                                                badan(koreksiForm),
                                                () => setKoreksiId(null),
                                            )
                                        }
                                    >
                                        {mengirim ? s.menyimpan : s.simpan}
                                    </button>
                                </div>
                            </div>
                        ) : null}
                    </article>
                ))}
                {daftar.length === 0 ? <p className="text-sm text-stone-500">{s.belumAdaData}</p> : null}
            </div>
            <div className="mt-4 space-y-3 border-t border-stone-100 pt-4 dark:border-stone-800">
                <BidangCppt nilai={form} ubah={(k, v) => setForm((lama) => ({ ...lama, [k]: v }))} />
                <GalatTeks pesan={galat} />
                <div className="flex justify-end">
                    <button
                        type="button"
                        className={btnPrimary}
                        disabled={mengirim}
                        onClick={() => void jalankan('/pelayanan/cppt', badan(form), () => setForm(CPPT_KOSONG))}
                    >
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </div>
            <ToastSukses toast={toast} onTutup={() => setToast(null)} />
        </Panel>
    );
}

// ---------------------------------------------------------------------------
// Penilaian
// ---------------------------------------------------------------------------

interface PenilaianBaris {
    id: number;
    jenis_skala: string;
    komponen: unknown;
    skor: number | null;
    kesimpulan: string | null;
}

/** Skala dikenal backend (`penilaian.rs`/`domain.rs`): hanya MORSE yang dinilai server. */
const SKALA_OPSI = ['MORSE', 'BARTHEL', 'DEKUBITUS'] as const;

export function PanelPenilaian({ pendaftaranId }: { pendaftaranId: number | null }) {
    const s = useKamus();
    const [daftar, setDaftar] = useState<PenilaianBaris[]>([]);
    const [jenisSkala, setJenisSkala] = useState<string>(SKALA_OPSI[0]);
    const [komponen, setKomponen] = useState('{}');
    const [kesimpulan, setKesimpulan] = useState('');
    const [galat, setGalat] = useState('');
    const [mengirim, setMengirim] = useState(false);
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    const muat = useCallback(async () => {
        if (pendaftaranId == null) return;
        try {
            setDaftar(await ambilJson<PenilaianBaris[]>(`/pelayanan/penilaian/${pendaftaranId}`));
        } catch (e) {
            setGalat(pesanGalat(e));
        }
    }, [pendaftaranId]);

    useEffect(() => {
        void muat();
    }, [muat]);

    if (pendaftaranId == null) return <TanpaPendaftaran judul={s.panelPenilaian} />;

    const catat = async () => {
        let komponenParsed: unknown;
        try {
            komponenParsed = JSON.parse(komponen) as unknown;
        } catch {
            setGalat('JSON tidak sah');
            return;
        }
        if (typeof komponenParsed !== 'object' || komponenParsed === null || Array.isArray(komponenParsed)) {
            setGalat('JSON tidak sah');
            return;
        }
        setMengirim(true);
        setGalat('');
        try {
            const balasan = await kirimJson<Balasan>('/pelayanan/penilaian', {
                pendaftaran_id: pendaftaranId,
                jenis_skala: jenisSkala,
                komponen: komponenParsed,
                kesimpulan: teksAtauNull(kesimpulan),
            });
            setToast({ pesan: balasan.message, kunci: Date.now() });
            await muat();
        } catch (e) {
            setGalat(pesanGalat(e));
        } finally {
            setMengirim(false);
        }
    };

    return (
        <Panel judul={s.panelPenilaian}>
            <div className="space-y-2">
                {daftar.map((b) => (
                    <p key={b.id} className="text-sm break-words">
                        <span className="font-medium">{b.jenis_skala}</span>
                        {b.skor != null ? (
                            <span>
                                {' '}
                                · {s.skor}: {b.skor}
                            </span>
                        ) : null}
                        {b.kesimpulan ? <span> · {b.kesimpulan}</span> : null}
                        <span className="block font-mono text-xs text-stone-500">{JSON.stringify(b.komponen)}</span>
                    </p>
                ))}
                {daftar.length === 0 ? <p className="text-sm text-stone-500">{s.belumAdaData}</p> : null}
            </div>
            <div className="mt-4 grid gap-4 border-t border-stone-100 pt-4 sm:grid-cols-2 dark:border-stone-800">
                <Field label={s.skala}>
                    <select value={jenisSkala} onChange={(e) => setJenisSkala(e.target.value)} className={inputCls}>
                        {SKALA_OPSI.map((opsi) => (
                            <option key={opsi} value={opsi}>
                                {opsi}
                            </option>
                        ))}
                    </select>
                </Field>
                <Field label={s.kesimpulan}>
                    <input value={kesimpulan} onChange={(e) => setKesimpulan(e.target.value)} className={inputCls} />
                </Field>
                <div className="sm:col-span-2">
                    <Field label={s.komponen}>
                        <textarea
                            value={komponen}
                            onChange={(e) => setKomponen(e.target.value)}
                            rows={4}
                            className={`${inputCls} font-mono`}
                            spellCheck={false}
                        />
                    </Field>
                </div>
            </div>
            <GalatTeks pesan={galat} />
            <div className="mt-3 flex justify-end">
                <button type="button" className={btnPrimary} disabled={mengirim} onClick={() => void catat()}>
                    {mengirim ? s.menyimpan : s.simpan}
                </button>
            </div>
            <ToastSukses toast={toast} onTutup={() => setToast(null)} />
        </Panel>
    );
}

// ---------------------------------------------------------------------------
// Triase
// ---------------------------------------------------------------------------

interface TriaseBaris {
    id: number;
    pendaftaran_id: number;
    gcs: number | null;
    kesadaran: string | null;
    tingkat: string | null;
    alasan_tingkat: string | null;
    final: boolean;
}

/** Nilai persis validasi `one_of` di `triase.rs`. */
const TINGKAT_TRIASE = ['resusitasi', 'emergency', 'urgent', 'less_urgent', 'non_urgent', 'doa'] as const;

const FIELD_TRISE_ANGKA = [
    'gcs_mata',
    'gcs_verbal',
    'gcs_motorik',
    'sistolik',
    'diastolik',
    'frek_nafas',
    'frek_nadi',
    'suhu',
    'saturasi',
    'skala_nyeri',
] as const;

type KunciTriaseAngka = (typeof FIELD_TRISE_ANGKA)[number];

export function PanelTriase({ pendaftaranId }: { pendaftaranId: number | null }) {
    const s = useKamus();
    const [daftar, setDaftar] = useState<TriaseBaris[]>([]);
    const [angka, setAngka] = useState<Record<KunciTriaseAngka, string>>({
        gcs_mata: '',
        gcs_verbal: '',
        gcs_motorik: '',
        sistolik: '',
        diastolik: '',
        frek_nafas: '',
        frek_nadi: '',
        suhu: '',
        saturasi: '',
        skala_nyeri: '',
    });
    const [tingkat, setTingkat] = useState('');
    const [alasan, setAlasan] = useState('');
    const [finalHasil, setFinalHasil] = useState(false);
    const [galat, setGalat] = useState('');
    const [mengirim, setMengirim] = useState(false);
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    const muat = useCallback(async () => {
        if (pendaftaranId == null) return;
        try {
            setDaftar(await ambilJson<TriaseBaris[]>('/pelayanan/triase'));
        } catch (e) {
            setGalat(pesanGalat(e));
        }
    }, [pendaftaranId]);

    useEffect(() => {
        void muat();
    }, [muat]);

    if (pendaftaranId == null) return <TanpaPendaftaran judul={s.panelTriase} />;

    const labelAngka: Record<KunciTriaseAngka, string> = {
        gcs_mata: s.gcsMata,
        gcs_verbal: s.gcsVerbal,
        gcs_motorik: s.gcsMotorik,
        sistolik: s.sistolik,
        diastolik: s.diastolik,
        frek_nafas: s.frekNafas,
        frek_nadi: s.frekNadi,
        suhu: s.suhu,
        saturasi: s.saturasi,
        skala_nyeri: s.skalaNyeri,
    };

    const catat = async () => {
        setMengirim(true);
        setGalat('');
        try {
            const balasan = await kirimJson<Balasan>('/pelayanan/triase', {
                pendaftaran_id: pendaftaranId,
                gcs_mata: angkaAtauNull(angka.gcs_mata),
                gcs_verbal: angkaAtauNull(angka.gcs_verbal),
                gcs_motorik: angkaAtauNull(angka.gcs_motorik),
                sistolik: angkaAtauNull(angka.sistolik),
                diastolik: angkaAtauNull(angka.diastolik),
                frek_nafas: angkaAtauNull(angka.frek_nafas),
                frek_nadi: angkaAtauNull(angka.frek_nadi),
                suhu: angkaAtauNull(angka.suhu),
                saturasi: angkaAtauNull(angka.saturasi),
                skala_nyeri: angkaAtauNull(angka.skala_nyeri),
                tingkat,
                alasan_tingkat: teksAtauNull(alasan),
                final_hasil: finalHasil,
            });
            setToast({ pesan: balasan.message, kunci: Date.now() });
            await muat();
        } catch (e) {
            setGalat(pesanGalat(e));
        } finally {
            setMengirim(false);
        }
    };

    const finalkan = async (id: number) => {
        setMengirim(true);
        setGalat('');
        try {
            const balasan = await kirimJson<Balasan>(`/pelayanan/triase/${id}/final`, {});
            setToast({ pesan: balasan.message, kunci: Date.now() });
            await muat();
        } catch (e) {
            setGalat(pesanGalat(e));
        } finally {
            setMengirim(false);
        }
    };

    return (
        <Panel judul={s.panelTriase}>
            <div className="divide-y divide-stone-100 dark:divide-stone-800">
                {daftar.map((b) => (
                    <div key={b.id} className="flex flex-wrap items-center gap-2 py-2 text-sm">
                        <span className="font-medium break-words">
                            {s.tingkatTriase}: {b.tingkat ?? '—'}
                        </span>
                        {b.gcs != null ? <span>GCS {b.gcs}</span> : null}
                        {b.kesadaran ? <span>{b.kesadaran}</span> : null}
                        {b.alasan_tingkat ? <span className="break-words">· {b.alasan_tingkat}</span> : null}
                        <span className="text-xs text-stone-500">{b.final ? s.selesai : s.stProses}</span>
                        {!b.final ? (
                            <button
                                type="button"
                                className={kelasAksiKecil}
                                disabled={mengirim}
                                onClick={() => void finalkan(b.id)}
                            >
                                {s.finalkan}
                            </button>
                        ) : null}
                    </div>
                ))}
                {daftar.length === 0 ? <p className="py-2 text-sm text-stone-500">{s.belumAdaData}</p> : null}
            </div>
            <div className="mt-4 grid gap-4 border-t border-stone-100 pt-4 sm:grid-cols-2 lg:grid-cols-3 dark:border-stone-800">
                {FIELD_TRISE_ANGKA.map((kunci) => (
                    <InputAngka
                        key={kunci}
                        label={labelAngka[kunci]}
                        langkah={kunci === 'suhu' ? 'any' : '1'}
                        nilai={angka[kunci]}
                        ubah={(v) => setAngka((lama) => ({ ...lama, [kunci]: v }))}
                    />
                ))}
                <Field label={s.tingkatTriase}>
                    <select value={tingkat} onChange={(e) => setTingkat(e.target.value)} className={inputCls}>
                        <option value="">{s.pilih}</option>
                        {TINGKAT_TRIASE.map((t) => (
                            <option key={t} value={t}>
                                {t}
                            </option>
                        ))}
                    </select>
                </Field>
                <Field label={s.alasanTingkat}>
                    <input value={alasan} onChange={(e) => setAlasan(e.target.value)} className={inputCls} />
                </Field>
            </div>
            <label className="mt-3 flex items-center gap-2 text-sm">
                <input
                    type="checkbox"
                    checked={finalHasil}
                    onChange={(e) => setFinalHasil(e.target.checked)}
                    className="size-4"
                />
                {s.hasilFinal}
            </label>
            <GalatTeks pesan={galat} />
            <div className="mt-3 flex justify-end">
                <button
                    type="button"
                    className={btnPrimary}
                    disabled={mengirim || !tingkat}
                    onClick={() => void catat()}
                >
                    {mengirim ? s.menyimpan : s.simpan}
                </button>
            </div>
            <ToastSukses toast={toast} onTutup={() => setToast(null)} />
        </Panel>
    );
}

// ---------------------------------------------------------------------------
// Operasi
// ---------------------------------------------------------------------------

export function PanelOperasi({ pendaftaranId }: { pendaftaranId: number | null }) {
    const s = useKamus();
    const [namaOperasi, setNamaOperasi] = useState('');
    const [golongan, setGolongan] = useState('elective');
    const [jenisOperasi, setJenisOperasi] = useState('');
    const [tanggalMulai, setTanggalMulai] = useState('');
    const [laporanAwal, setLaporanAwal] = useState('');
    const [pakaiImplan, setPakaiImplan] = useState(false);
    const [jenisImplan, setJenisImplan] = useState('');
    const [namaImplan, setNamaImplan] = useState('');
    const [noSeriImplan, setNoSeriImplan] = useState('');
    const [operasiId, setOperasiId] = useState<number | null>(null);
    const [waktuSelesai, setWaktuSelesai] = useState('');
    const [laporanSelesai, setLaporanSelesai] = useState('');
    const [alasanBatal, setAlasanBatal] = useState('');
    const [galat, setGalat] = useState('');
    const [mengirim, setMengirim] = useState(false);
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    if (pendaftaranId == null) return <TanpaPendaftaran judul={s.panelOperasi} />;

    const jalankan = async (url: string, badan: unknown, sesudah?: (balasan: BalasanId) => void) => {
        setMengirim(true);
        setGalat('');
        try {
            const balasan = await kirimJson<BalasanId>(url, badan);
            setToast({ pesan: balasan.message, kunci: Date.now() });
            sesudah?.(balasan);
        } catch (e) {
            setGalat(pesanGalat(e));
        } finally {
            setMengirim(false);
        }
    };

    return (
        <Panel judul={s.panelOperasi}>
            <div className="grid gap-4 sm:grid-cols-2">
                <Field label={s.namaOperasi}>
                    <input value={namaOperasi} onChange={(e) => setNamaOperasi(e.target.value)} className={inputCls} />
                </Field>
                <Field label={s.golonganOperasi}>
                    <select value={golongan} onChange={(e) => setGolongan(e.target.value)} className={inputCls}>
                        <option value="elective">elective</option>
                        <option value="emergency">emergency</option>
                        <option value="cito">cito</option>
                    </select>
                </Field>
                <Field label={s.jenisOperasi}>
                    <input
                        value={jenisOperasi}
                        onChange={(e) => setJenisOperasi(e.target.value)}
                        className={inputCls}
                    />
                </Field>
                <Field label={s.tanggalMulai}>
                    <input
                        type="datetime-local"
                        value={tanggalMulai}
                        onChange={(e) => setTanggalMulai(e.target.value)}
                        className={inputCls}
                    />
                </Field>
                <div className="sm:col-span-2">
                    <Field label={s.laporanOperasi}>
                        <textarea
                            value={laporanAwal}
                            onChange={(e) => setLaporanAwal(e.target.value)}
                            rows={3}
                            className={inputCls}
                        />
                    </Field>
                </div>
            </div>
            <label className="mt-3 flex items-center gap-2 text-sm">
                <input
                    type="checkbox"
                    checked={pakaiImplan}
                    onChange={(e) => setPakaiImplan(e.target.checked)}
                    className="size-4"
                />
                {s.menggunakanImplan}
            </label>
            {pakaiImplan ? (
                <div className="mt-3 grid gap-4 sm:grid-cols-3">
                    <Field label={s.jenisImplan}>
                        <input
                            value={jenisImplan}
                            onChange={(e) => setJenisImplan(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.namaImplan}>
                        <input
                            value={namaImplan}
                            onChange={(e) => setNamaImplan(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.noSeriImplan}>
                        <input
                            value={noSeriImplan}
                            onChange={(e) => setNoSeriImplan(e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                </div>
            ) : null}
            <div className="mt-3 flex justify-end">
                <button
                    type="button"
                    className={btnPrimary}
                    disabled={mengirim || !namaOperasi.trim() || !tanggalMulai}
                    onClick={() =>
                        void jalankan(
                            '/pelayanan/operasi',
                            {
                                pendaftaran_id: pendaftaranId,
                                nama_operasi: namaOperasi,
                                golongan_operasi: golongan,
                                jenis_operasi: teksAtauNull(jenisOperasi),
                                tanggal_mulai: tanggalMulai,
                                laporan_operasi: teksAtauNull(laporanAwal),
                                menggunakan_implan: pakaiImplan,
                                jenis_implan: pakaiImplan ? teksAtauNull(jenisImplan) : null,
                                nama_implan: pakaiImplan ? teksAtauNull(namaImplan) : null,
                                no_seri_implan: pakaiImplan ? teksAtauNull(noSeriImplan) : null,
                            },
                            (balasan) => setOperasiId(balasan.data.id),
                        )
                    }
                >
                    {mengirim ? s.menyimpan : s.jadwalkanOperasi}
                </button>
            </div>

            <div className="mt-4 space-y-4 border-t border-stone-100 pt-4 dark:border-stone-800">
                {operasiId == null ? (
                    <p className="text-sm text-stone-500">{s.belumAdaData}</p>
                ) : (
                    <>
                        <div className="flex flex-wrap items-center gap-2">
                            <span className="text-sm font-medium">
                                {s.namaOperasi}: {namaOperasi || `#${operasiId}`}
                            </span>
                            <button
                                type="button"
                                className={btnSecondary}
                                disabled={mengirim}
                                onClick={() => void jalankan(`/pelayanan/operasi/${operasiId}/mulai`, {})}
                            >
                                {s.mulai}
                            </button>
                        </div>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field label={s.waktuSelesai}>
                                <input
                                    type="datetime-local"
                                    value={waktuSelesai}
                                    onChange={(e) => setWaktuSelesai(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                            <Field label={s.laporanOperasi}>
                                <textarea
                                    value={laporanSelesai}
                                    onChange={(e) => setLaporanSelesai(e.target.value)}
                                    rows={2}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                        <div className="flex justify-end">
                            <button
                                type="button"
                                className={btnPrimary}
                                disabled={mengirim || !waktuSelesai || !laporanSelesai.trim()}
                                onClick={() =>
                                    void jalankan(`/pelayanan/operasi/${operasiId}/selesai`, {
                                        waktu_selesai: waktuSelesai,
                                        laporan_operasi: laporanSelesai,
                                    })
                                }
                            >
                                {s.selesai}
                            </button>
                        </div>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field label={s.alasanPembatalan}>
                                <input
                                    value={alasanBatal}
                                    onChange={(e) => setAlasanBatal(e.target.value)}
                                    className={inputCls}
                                />
                            </Field>
                        </div>
                        <div className="flex justify-end">
                            <button
                                type="button"
                                className={btnSecondary}
                                disabled={mengirim || !alasanBatal.trim()}
                                onClick={() =>
                                    void jalankan(`/pelayanan/operasi/${operasiId}/batal`, { alasan: alasanBatal })
                                }
                            >
                                {s.batal}
                            </button>
                        </div>
                    </>
                )}
            </div>
            <GalatTeks pesan={galat} />
            <ToastSukses toast={toast} onTutup={() => setToast(null)} />
        </Panel>
    );
}

// ---------------------------------------------------------------------------
// Obstetri
// ---------------------------------------------------------------------------

/** Nilai persis validasi `one_of` di `obstetri.rs`. */
const CARA_PERSALINAN = ['spontan', 'forseps', 'vacuum', 'sectio_caesarea'] as const;

export function PanelObstetri({ pendaftaranId }: { pendaftaranId: number | null }) {
    const s = useKamus();
    const [periksa, setPeriksa] = useState({
        usia_gestasi_minggu: '',
        metode_rencana_lahir: '',
        gravidah: '',
        paritas: '',
        detak_jantung_janin: '',
        posisi_janin: '',
        catatan: '',
    });
    const [bersalin, setBersalin] = useState({
        cara: 'spontan',
        tanggal_persalinan: '',
        umur_gestasi_minggu: '',
        penyulit_maternal: '',
        penyulit_neonatal: '',
    });
    const [persalinanId, setPersalinanId] = useState<number | null>(null);
    const [lahir, setLahir] = useState({
        nama_bayi: '',
        jenis_kelamin: 'L',
        panjang_cm: '',
        berat_gram: '',
        astat_bayi: '',
        nama_ayah: '',
        nama_ibu: '',
    });
    const [galat, setGalat] = useState('');
    const [mengirim, setMengirim] = useState(false);
    const [toast, setToast] = useState<{ pesan: string; kunci: number } | null>(null);

    if (pendaftaranId == null) return <TanpaPendaftaran judul={s.panelObstetri} />;

    const jalankan = async (url: string, badan: unknown, sesudah?: (balasan: BalasanId) => void) => {
        setMengirim(true);
        setGalat('');
        try {
            const balasan = await kirimJson<BalasanId>(url, badan);
            setToast({ pesan: balasan.message, kunci: Date.now() });
            sesudah?.(balasan);
        } catch (e) {
            setGalat(pesanGalat(e));
        } finally {
            setMengirim(false);
        }
    };

    const ubahPeriksa = (kunci: keyof typeof periksa, v: string) => setPeriksa((lama) => ({ ...lama, [kunci]: v }));
    const ubahBersalin = (kunci: keyof typeof bersalin, v: string) => setBersalin((lama) => ({ ...lama, [kunci]: v }));
    const ubahLahir = (kunci: keyof typeof lahir, v: string) => setLahir((lama) => ({ ...lama, [kunci]: v }));

    return (
        <Panel judul={s.panelObstetri}>
            <h3 className="mb-3 text-sm font-medium">{s.pemeriksaanKehamilan}</h3>
            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                <InputAngka
                    label={s.usiaGestasiMinggu}
                    nilai={periksa.usia_gestasi_minggu}
                    ubah={(v) => ubahPeriksa('usia_gestasi_minggu', v)}
                />
                <Field label={s.metodeRencanaLahir}>
                    <input
                        value={periksa.metode_rencana_lahir}
                        onChange={(e) => ubahPeriksa('metode_rencana_lahir', e.target.value)}
                        className={inputCls}
                    />
                </Field>
                <InputAngka label={s.gravidah} nilai={periksa.gravidah} ubah={(v) => ubahPeriksa('gravidah', v)} />
                <InputAngka label={s.paritas} nilai={periksa.paritas} ubah={(v) => ubahPeriksa('paritas', v)} />
                <InputAngka
                    label={s.detakJantungJanin}
                    nilai={periksa.detak_jantung_janin}
                    ubah={(v) => ubahPeriksa('detak_jantung_janin', v)}
                />
                <Field label={s.posisiJanin}>
                    <input
                        value={periksa.posisi_janin}
                        onChange={(e) => ubahPeriksa('posisi_janin', e.target.value)}
                        className={inputCls}
                    />
                </Field>
                <div className="sm:col-span-2 lg:col-span-3">
                    <Field label={s.catatan}>
                        <textarea
                            value={periksa.catatan}
                            onChange={(e) => ubahPeriksa('catatan', e.target.value)}
                            rows={3}
                            className={inputCls}
                        />
                    </Field>
                </div>
            </div>
            <div className="mt-3 flex justify-end">
                <button
                    type="button"
                    className={btnPrimary}
                    disabled={mengirim}
                    onClick={() =>
                        void jalankan('/pelayanan/obstetri/pemeriksaan', {
                            pendaftaran_id: pendaftaranId,
                            usia_gestasi_minggu: angkaAtauNull(periksa.usia_gestasi_minggu),
                            metode_rencana_lahir: teksAtauNull(periksa.metode_rencana_lahir),
                            gravidah: angkaAtauNull(periksa.gravidah),
                            paritas: angkaAtauNull(periksa.paritas),
                            detak_jantung_janin: angkaAtauNull(periksa.detak_jantung_janin),
                            posisi_janin: teksAtauNull(periksa.posisi_janin),
                            catatan: teksAtauNull(periksa.catatan),
                        })
                    }
                >
                    {mengirim ? s.menyimpan : s.simpan}
                </button>
            </div>

            <div className="mt-6 border-t border-stone-100 pt-4 dark:border-stone-800">
                <h3 className="mb-3 text-sm font-medium">{s.persalinan}</h3>
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                    <Field label={s.caraPersalinan}>
                        <select
                            value={bersalin.cara}
                            onChange={(e) => ubahBersalin('cara', e.target.value)}
                            className={inputCls}
                        >
                            {CARA_PERSALINAN.map((cara) => (
                                <option key={cara} value={cara}>
                                    {cara}
                                </option>
                            ))}
                        </select>
                    </Field>
                    <Field label={s.tanggalPersalinan}>
                        <input
                            type="datetime-local"
                            value={bersalin.tanggal_persalinan}
                            onChange={(e) => ubahBersalin('tanggal_persalinan', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <InputAngka
                        label={s.usiaGestasiMinggu}
                        nilai={bersalin.umur_gestasi_minggu}
                        ubah={(v) => ubahBersalin('umur_gestasi_minggu', v)}
                    />
                    <Field label={s.penyulitMaternal}>
                        <input
                            value={bersalin.penyulit_maternal}
                            onChange={(e) => ubahBersalin('penyulit_maternal', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                    <Field label={s.penyulitNeonatal}>
                        <input
                            value={bersalin.penyulit_neonatal}
                            onChange={(e) => ubahBersalin('penyulit_neonatal', e.target.value)}
                            className={inputCls}
                        />
                    </Field>
                </div>
                <div className="mt-3 flex justify-end">
                    <button
                        type="button"
                        className={btnPrimary}
                        disabled={mengirim || !bersalin.tanggal_persalinan}
                        onClick={() =>
                            void jalankan(
                                '/pelayanan/obstetri/persalinan',
                                {
                                    pendaftaran_id: pendaftaranId,
                                    cara: bersalin.cara,
                                    tanggal_persalinan: bersalin.tanggal_persalinan,
                                    umur_gestasi_minggu: angkaAtauNull(bersalin.umur_gestasi_minggu),
                                    penyulit_maternal: teksAtauNull(bersalin.penyulit_maternal),
                                    penyulit_neonatal: teksAtauNull(bersalin.penyulit_neonatal),
                                },
                                (balasan) => setPersalinanId(balasan.data.id),
                            )
                        }
                    >
                        {mengirim ? s.menyimpan : s.simpan}
                    </button>
                </div>
            </div>

            <div className="mt-6 border-t border-stone-100 pt-4 dark:border-stone-800">
                <h3 className="mb-3 text-sm font-medium">{s.kelahiran}</h3>
                <fieldset disabled={persalinanId == null} className="disabled:opacity-50">
                    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        <Field label={s.namaBayi}>
                            <input
                                value={lahir.nama_bayi}
                                onChange={(e) => ubahLahir('nama_bayi', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.jenisKelaminBayi}>
                            <select
                                value={lahir.jenis_kelamin}
                                onChange={(e) => ubahLahir('jenis_kelamin', e.target.value)}
                                className={inputCls}
                            >
                                <option value="L">L</option>
                                <option value="P">P</option>
                            </select>
                        </Field>
                        <InputAngka
                            label={s.panjangCm}
                            nilai={lahir.panjang_cm}
                            ubah={(v) => ubahLahir('panjang_cm', v)}
                        />
                        <InputAngka
                            label={s.beratGram}
                            nilai={lahir.berat_gram}
                            ubah={(v) => ubahLahir('berat_gram', v)}
                        />
                        <Field label={s.astatBayi}>
                            <input
                                value={lahir.astat_bayi}
                                onChange={(e) => ubahLahir('astat_bayi', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.namaAyah}>
                            <input
                                value={lahir.nama_ayah}
                                onChange={(e) => ubahLahir('nama_ayah', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                        <Field label={s.namaIbu}>
                            <input
                                value={lahir.nama_ibu}
                                onChange={(e) => ubahLahir('nama_ibu', e.target.value)}
                                className={inputCls}
                            />
                        </Field>
                    </div>
                    {persalinanId == null ? <p className="mt-2 text-sm text-stone-500">{s.belumAdaData}</p> : null}
                    <div className="mt-3 flex justify-end">
                        <button
                            type="button"
                            className={btnPrimary}
                            disabled={mengirim || persalinanId == null || !lahir.nama_bayi.trim()}
                            onClick={() =>
                                void jalankan('/pelayanan/obstetri/kelahiran', {
                                    persalinan_id: persalinanId,
                                    nama_bayi: lahir.nama_bayi,
                                    jenis_kelamin: lahir.jenis_kelamin,
                                    panjang_cm: angkaAtauNull(lahir.panjang_cm),
                                    berat_gram: angkaAtauNull(lahir.berat_gram),
                                    astat_bayi: teksAtauNull(lahir.astat_bayi),
                                    nama_ayah: teksAtauNull(lahir.nama_ayah),
                                    nama_ibu: teksAtauNull(lahir.nama_ibu),
                                })
                            }
                        >
                            {mengirim ? s.menyimpan : s.simpan}
                        </button>
                    </div>
                </fieldset>
            </div>
            <GalatTeks pesan={galat} />
            <ToastSukses toast={toast} onTutup={() => setToast(null)} />
        </Panel>
    );
}
