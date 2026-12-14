import { router, usePage } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { ambilJson } from '../api';
import { kamus } from '../bahasa';
import type { SharedProps } from '../types';
import { btnPrimary, btnSecondary, Field, Flash, inputCls } from './Controls';
import {
    enc,
    FormTandaVital,
    KartuPasien,
    nilaiVitalDari,
    type AlergiOpsi,
    type DataPasienUmum,
    type GcsOpsi,
} from './Pelayanan';

export interface IcdOpsi {
    kode: string;
    nama: string;
    perlu_rujuk?: string;
}

export interface TindakanOpsi {
    id: number;
    kode: string;
    nama: string;
    kategori: number | null;
    tarif_perawat: number;
    tarif_dokter: number;
}

export interface HttOpsi {
    id: number;
    nama_pemeriksaan: string;
    htt_subpemeriksaans: { id: number; nama: string }[];
}

interface BarisDiet {
    jenis: string;
    anjuran: string;
    pantangan: string;
}

interface BarisIcd10 {
    kode: string;
    priority: string;
}

interface BarisObat {
    nama_obat: string;
    jumlah_diberikan: string;
    instruksi: string;
    signa: string;
    satuan_gudang: string;
}

/** Satu baris odontogram yang sudah tersimpan; nama field mengikuti model backend `Odontogram`. */
export interface OdontogramOpsi {
    tooth_number: string;
    diagnosis_code?: string | null;
    diagnosis_name?: string | null;
    procedure_code?: string | null;
    procedure_name?: string | null;
}

interface BarisGigi {
    diagnosis: string;
    diagnosisName: string;
    procedure: string;
    procedureName: string;
}

type PetaGigi = Record<string, BarisGigi>;

interface ObatTersedia {
    kode_obat: string;
    nama_obat: string;
    qty: number;
    satuan: string;
}

const kosongGigi = (): BarisGigi => ({ diagnosis: '', diagnosisName: '', procedure: '', procedureName: '' });

function gigiDari(daftar: OdontogramOpsi[] | undefined): PetaGigi {
    const peta: PetaGigi = {};
    for (const g of daftar ?? []) {
        if (g.tooth_number) {
            peta[g.tooth_number] = {
                diagnosis: g.diagnosis_code ?? '',
                diagnosisName: g.diagnosis_name ?? '',
                procedure: g.procedure_code ?? '',
                procedureName: g.procedure_name ?? '',
            };
        }
    }
    return peta;
}

function rentangGigi(mulai: string, akhir: string): string[] {
    const hasil: string[] = [];
    const langkah = Number(mulai) <= Number(akhir) ? 1 : -1;
    for (let n = Number(mulai); langkah > 0 ? n <= Number(akhir) : n >= Number(akhir); n += langkah) {
        hasil.push(String(n));
    }
    return hasil;
}

type BarisRecord = Record<string, unknown>;

function teks(v: unknown): string {
    return v == null
        ? ''
        : typeof v === 'string'
          ? v
          : typeof v === 'number' || typeof v === 'boolean'
            ? String(v)
            : JSON.stringify(v);
}

function barisDietDari(daftar: BarisRecord[] | undefined): BarisDiet[] {
    if (!daftar || daftar.length === 0) return [{ jenis: '', anjuran: '', pantangan: '' }];
    return daftar.map((d) => ({
        jenis: teks(d.jenis_diet),
        anjuran: teks(d.jenis_diet_makanan),
        pantangan: teks(d.jenis_diet_makanan_tidak),
    }));
}

function barisObatDari(daftar: BarisRecord[] | undefined): BarisObat[] {
    if (!daftar || daftar.length === 0) {
        return [{ nama_obat: '', jumlah_diberikan: '', instruksi: '', signa: '', satuan_gudang: '' }];
    }
    return daftar.map((o) => ({
        nama_obat: teks(o.nama_obat),
        jumlah_diberikan: teks(o.jumlah_diberikan),
        instruksi: teks(o.instruksi),
        signa: teks(o.signa),
        satuan_gudang: teks(o.satuan_gudang),
    }));
}

/** Form pemeriksaan SOAP dokter/bidan: tanda vital, SOAP teks, diet, tindakan, ICD, resep. */
export function FormSoap({
    jenis,
    pelayanan,
    norawat,
    soapTersimpan,
    soPerawat,
    existingDiet,
    tindakanSaved,
    obatSaved,
    savedIcd10,
    savedIcd9,
    gcsEye,
    gcsVerbal,
    gcsMotorik,
    gcsKesadaran,
    alergiData,
    httPemeriksaan,
    jenisDiet,
    makanan,
    tindakanOpts,
    icd10Opts,
    icd9Opts,
    existingOdontogram,
}: {
    jenis: 'dokter' | 'bidan';
    pelayanan: DataPasienUmum;
    norawat: string;
    soapTersimpan: BarisRecord | null;
    soPerawat: BarisRecord | null;
    existingDiet: BarisRecord[];
    tindakanSaved: { kode: string; nama: string; kategori: string; pelaksana: string; harga: string }[];
    obatSaved: BarisRecord[];
    savedIcd10: { kode: string; nama: string; priority: string | null }[];
    savedIcd9: { kode: string; nama: string }[];
    gcsEye?: GcsOpsi[];
    gcsVerbal?: GcsOpsi[];
    gcsMotorik?: GcsOpsi[];
    gcsKesadaran?: GcsOpsi[];
    alergiData?: AlergiOpsi[];
    httPemeriksaan?: HttOpsi[];
    jenisDiet?: { id: number; nama: string }[];
    makanan?: { id: number; nama: string }[];
    tindakanOpts?: TindakanOpsi[];
    icd10Opts?: IcdOpsi[];
    icd9Opts?: IcdOpsi[];
    existingOdontogram?: OdontogramOpsi[];
}) {
    const propsHalaman = usePage<SharedProps>().props;
    const s = kamus[propsHalaman.tampilan.bahasa];
    const ubahMode = soapTersimpan !== null;

    const [vital, setVital] = useState<Record<string, string>>(() =>
        nilaiVitalDari((soPerawat ?? soapTersimpan) as BarisRecord | null),
    );
    const ubahVital = (kunci: string, v: string) => setVital((lama) => ({ ...lama, [kunci]: v }));

    const [teksSoap, setTeksSoap] = useState(() => ({
        anamnesa: teks(soapTersimpan?.anamnesa),
        assesmen: teks(soapTersimpan?.assesmen),
        expertise: teks(soapTersimpan?.expertise),
        evaluasi: teks(soapTersimpan?.evaluasi),
        plan: teks(soapTersimpan?.plan),
        htt: teks(soapTersimpan?.htt),
    }));
    const ubahTeks = (kunci: keyof typeof teksSoap, v: string) => setTeksSoap((lama) => ({ ...lama, [kunci]: v }));

    const [dietRows, setDietRows] = useState<BarisDiet[]>(() => barisDietDari(existingDiet));
    const [tindakanRows, setTindakanRows] = useState(() =>
        tindakanSaved.length > 0
            ? tindakanSaved.map((t) => ({ kode: t.kode, pelaksana: t.pelaksana, harga: t.harga }))
            : [{ kode: '', pelaksana: '', harga: '' }],
    );
    const [icd10Rows, setIcd10Rows] = useState<BarisIcd10[]>(() =>
        savedIcd10.length > 0
            ? savedIcd10.map((i) => ({ kode: i.kode, priority: teks(i.priority) }))
            : [{ kode: '', priority: '1' }],
    );
    const [icd9Rows, setIcd9Rows] = useState<{ kode: string }[]>(() =>
        savedIcd9.length > 0 ? savedIcd9.map((i) => ({ kode: i.kode })) : [{ kode: '' }],
    );
    const [obatRows, setObatRows] = useState<BarisObat[]>(() => barisObatDari(obatSaved));
    const [saranObat, setSaranObat] = useState<ObatTersedia[]>([]);
    const timerObat = useRef<number | undefined>(undefined);
    const urutanObat = useRef(0);
    const [galat, setGalat] = useState<Record<string, string>>({});
    const [mengirim, setMengirim] = useState(false);

    const [petaGigi, setPetaGigi] = useState<PetaGigi>(() => gigiDari(existingOdontogram));
    const [gigiAktif, setGigiAktif] = useState<string | null>(null);

    const tindakanTerpilih = (kode: string) => tindakanOpts?.find((t) => t.kode === kode);

    const ubahGigi = (kunci: keyof BarisGigi, v: string) => {
        if (!gigiAktif) return;
        setPetaGigi((lama) => ({
            ...lama,
            [gigiAktif]: { ...(lama[gigiAktif] ?? kosongGigi()), [kunci]: v },
        }));
    };

    const gigiTerisi = (nomor: string) => {
        const g = petaGigi[nomor];
        return Boolean(g && (g.diagnosis.trim() || g.procedure.trim()));
    };

    const cariObat = (kata: string) => {
        window.clearTimeout(timerObat.current);
        const urutan = ++urutanObat.current;
        if (!kata.trim()) {
            setSaranObat([]);
            return;
        }
        timerObat.current = window.setTimeout(() => {
            void ambilJson<{ success: boolean; data: ObatTersedia[] }>(
                `/api/apotek/obat-tersedia?search=${encodeURIComponent(kata)}&limit=20`,
            )
                .then((balasan) => {
                    if (urutanObat.current === urutan) {
                        setSaranObat(Array.isArray(balasan?.data) ? balasan.data : []);
                    }
                })
                .catch(() => undefined);
        }, 300);
    };

    const simpan = () => {
        const tindakanAktif = tindakanRows.filter((r) => r.kode.trim());
        const icd10Aktif = icd10Rows.filter((r) => r.kode.trim());
        const icd9Aktif = icd9Rows.filter((r) => r.kode.trim());
        const dietAktif = dietRows.filter((r) => r.jenis.trim() || r.anjuran.trim() || r.pantangan.trim());
        const obatAktif = obatRows.filter((r) => r.nama_obat.trim());

        const payload = {
            nomor_rm: pelayanan.nomor_rm,
            nama: pelayanan.nama,
            no_rawat: norawat,
            seks: pelayanan.jenis_kelamin,
            penjamin: pelayanan.penjamin,
            tanggal_lahir: pelayanan.tanggal_lahir || null,
            umur: pelayanan.umur || null,
            sistol: vital.sistol || null,
            distol: vital.distol || null,
            tensi: vital.tensi || null,
            suhu: vital.suhu || null,
            nadi: vital.nadi || null,
            rr: vital.rr || null,
            tinggi: vital.tinggi || null,
            berat: vital.berat || null,
            spo2: vital.spo2 || null,
            lingkar_perut: vital.lingkar_perut || null,
            nilai_bmi: vital.nilai_bmi || null,
            status_bmi: vital.status_bmi || null,
            jenis_alergi: vital.jenis_alergi || null,
            alergi: vital.alergi || null,
            eye: vital.eye === '' ? null : Number(vital.eye),
            verbal: vital.verbal === '' ? null : Number(vital.verbal),
            motorik: vital.motorik === '' ? null : Number(vital.motorik),
            htt: teksSoap.htt || null,
            anamnesa: teksSoap.anamnesa || null,
            assesmen: teksSoap.assesmen || null,
            expertise: teksSoap.expertise || null,
            evaluasi: teksSoap.evaluasi || null,
            plan: teksSoap.plan || null,
            diet_jenis: dietAktif.map((r) => r.jenis),
            diet_anjuran: dietAktif.map((r) => r.anjuran),
            diet_pantangan: dietAktif.map((r) => r.pantangan),
            diet_list: dietAktif.map((r) => ({
                jenis_diet: r.jenis,
                jenis_diet_makanan: r.anjuran,
                jenis_diet_makanan_tidak: r.pantangan,
            })),
            tindakan_kode: tindakanAktif.map((r) => r.kode),
            tindakan_nama: tindakanAktif.map((r) => tindakanTerpilih(r.kode)?.nama ?? ''),
            tindakan_kategori: tindakanAktif.map((r) => String(tindakanTerpilih(r.kode)?.kategori ?? '')),
            tindakan_pelaksana: tindakanAktif.map((r) => r.pelaksana),
            tindakan_harga: tindakanAktif.map((r) => r.harga || '0'),
            icd10_code: icd10Aktif.map((r) => r.kode),
            icd10_name: icd10Aktif.map((r) => icd10Opts?.find((o) => o.kode === r.kode)?.nama ?? ''),
            icd10_priority: icd10Aktif.map((r) => r.priority),
            icd9_code: icd9Aktif.map((r) => r.kode),
            icd9_name: icd9Aktif.map((r) => icd9Opts?.find((o) => o.kode === r.kode)?.nama ?? ''),
            resep_data: JSON.stringify(
                obatAktif.map((r) => ({
                    nama_obat: r.nama_obat,
                    jumlah_diberikan: r.jumlah_diberikan,
                    instruksi: r.instruksi,
                    signa: r.signa,
                    satuan_gudang: r.satuan_gudang,
                })),
            ),
            tooth_elements:
                jenis === 'dokter'
                    ? JSON.stringify(
                          Object.entries(petaGigi)
                              .filter(([, g]) => g.diagnosis.trim() || g.procedure.trim())
                              .map(([toothNumber, g]) => ({
                                  toothNumber,
                                  diagnosis: g.diagnosis,
                                  diagnosisName: g.diagnosisName,
                                  procedure: g.procedure,
                                  procedureName: g.procedureName,
                              })),
                      )
                    : null,
        };

        setMengirim(true);
        setGalat({});
        const opsi = {
            preserveScroll: true,
            onError: (e: Record<string, string>) => setGalat(e),
            onFinish: () => setMengirim(false),
        };
        if (ubahMode) {
            router.put(`/pelayanan/soap-${jenis}/${enc(norawat)}`, payload, opsi);
        } else {
            router.post(`/pelayanan/soap-${jenis}`, payload, opsi);
        }
    };

    const galatAtas = Object.entries(galat)
        .map(([k, v]) => `${k}: ${v}`)
        .join(' · ');

    const tombolTambah = (onKlik: () => void) => (
        <button type="button" className={`${btnSecondary} px-2.5 py-1.5 text-xs`} onClick={onKlik}>
            <i className="fa-solid fa-plus" aria-hidden="true" /> {s.tambahBarisLagi}
        </button>
    );

    const kotakTombolHapus = (onKlik: () => void) => (
        <button
            type="button"
            className="rounded-md p-2 text-red-600 hover:bg-red-50 dark:hover:bg-red-950/40"
            aria-label={s.hapus}
            onClick={onKlik}
        >
            <i className="fa-solid fa-trash" aria-hidden="true" />
        </button>
    );

    const aktif = gigiAktif ? (petaGigi[gigiAktif] ?? kosongGigi()) : null;
    const barisAtasKanan = rentangGigi('18', '11');
    const barisAtasKiri = rentangGigi('21', '28');
    const barisBawahKanan = rentangGigi('48', '41');
    const barisBawahKiri = rentangGigi('31', '38');

    const tombolGigi = (nomor: string) => {
        const terpilih = gigiAktif === nomor;
        const terisi = gigiTerisi(nomor);
        return (
            <button
                key={nomor}
                type="button"
                onClick={() => setGigiAktif(terpilih ? null : nomor)}
                aria-pressed={terpilih}
                className={`rounded-md border px-2 py-1 font-mono text-xs ${
                    terpilih
                        ? 'border-teal-700 bg-teal-700 text-white dark:border-teal-500 dark:bg-teal-600'
                        : terisi
                          ? 'border-teal-300 bg-teal-50 text-teal-800 hover:bg-teal-100 dark:border-teal-800 dark:bg-teal-950/40 dark:text-teal-200 dark:hover:bg-teal-950'
                          : 'border-stone-300 bg-white text-stone-700 hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-900 dark:text-stone-300 dark:hover:bg-stone-800'
                }`}
            >
                {nomor}
            </button>
        );
    };

    return (
        <div className="space-y-4">
            <Flash />
            <KartuPasien pelayanan={pelayanan} />
            {galatAtas ? (
                <p className="rounded-lg bg-red-50 px-4 py-3 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-200">
                    {galatAtas}
                </p>
            ) : null}

            <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="mb-3 text-sm font-semibold">{s.tandaVital}</h2>
                <FormTandaVital
                    nilai={vital}
                    ubah={ubahVital}
                    galat={galat}
                    gcsEye={gcsEye}
                    gcsVerbal={gcsVerbal}
                    gcsMotorik={gcsMotorik}
                    gcsKesadaran={gcsKesadaran}
                    alergiData={alergiData}
                />
            </section>

            <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <h2 className="mb-3 text-sm font-semibold">SOAP</h2>
                <div className="grid gap-4 sm:grid-cols-2">
                    {(
                        [
                            ['anamnesa', s.anamnesa],
                            ['assesmen', s.assesmen],
                            ['expertise', s.expertise],
                            ['evaluasi', s.evaluasi],
                            ['plan', s.plan],
                        ] as [keyof typeof teksSoap, string][]
                    ).map(([kunci, label]) => (
                        <Field key={kunci} label={label} error={galat[kunci]}>
                            <textarea
                                value={teksSoap[kunci]}
                                onChange={(e) => ubahTeks(kunci, e.target.value)}
                                rows={3}
                                className={inputCls}
                            />
                        </Field>
                    ))}
                    {httPemeriksaan ? (
                        <Field label={s.htt} error={galat.htt}>
                            <select
                                value={teksSoap.htt}
                                onChange={(e) => ubahTeks('htt', e.target.value)}
                                className={inputCls}
                            >
                                <option value="">{s.pilih}</option>
                                {httPemeriksaan.map((h) => (
                                    <option key={h.id} value={h.nama_pemeriksaan}>
                                        {h.nama_pemeriksaan}
                                    </option>
                                ))}
                            </select>
                        </Field>
                    ) : null}
                </div>
            </section>

            <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="mb-3 flex items-center justify-between">
                    <h2 className="text-sm font-semibold">{s.diet}</h2>
                    {tombolTambah(() => setDietRows((lama) => [...lama, { jenis: '', anjuran: '', pantangan: '' }]))}
                </div>
                <div className="space-y-2">
                    {dietRows.map((r, i) => (
                        <div key={i} className="flex flex-wrap items-end gap-2">
                            {jenisDiet ? (
                                <select
                                    value={r.jenis}
                                    onChange={(e) =>
                                        setDietRows((lama) =>
                                            lama.map((b, j) => (j === i ? { ...b, jenis: e.target.value } : b)),
                                        )
                                    }
                                    className={`${inputCls} w-48`}
                                    aria-label={s.diet}
                                >
                                    <option value="">{s.pilih}</option>
                                    {jenisDiet.map((d) => (
                                        <option key={d.id} value={d.nama}>
                                            {d.nama}
                                        </option>
                                    ))}
                                </select>
                            ) : (
                                <input
                                    value={r.jenis}
                                    onChange={(e) =>
                                        setDietRows((lama) =>
                                            lama.map((b, j) => (j === i ? { ...b, jenis: e.target.value } : b)),
                                        )
                                    }
                                    placeholder={s.diet}
                                    className={`${inputCls} w-48`}
                                />
                            )}
                            {makanan ? (
                                <>
                                    <select
                                        value={r.anjuran}
                                        onChange={(e) =>
                                            setDietRows((lama) =>
                                                lama.map((b, j) => (j === i ? { ...b, anjuran: e.target.value } : b)),
                                            )
                                        }
                                        className={`${inputCls} w-48`}
                                        aria-label={s.satuan}
                                    >
                                        <option value="">{s.pilih}</option>
                                        {makanan.map((m) => (
                                            <option key={m.id} value={m.nama}>
                                                {m.nama}
                                            </option>
                                        ))}
                                    </select>
                                    <select
                                        value={r.pantangan}
                                        onChange={(e) =>
                                            setDietRows((lama) =>
                                                lama.map((b, j) => (j === i ? { ...b, pantangan: e.target.value } : b)),
                                            )
                                        }
                                        className={`${inputCls} w-48`}
                                        aria-label={s.satuan}
                                    >
                                        <option value="">{s.pilih}</option>
                                        {makanan.map((m) => (
                                            <option key={m.id} value={m.nama}>
                                                {m.nama}
                                            </option>
                                        ))}
                                    </select>
                                </>
                            ) : null}
                            {kotakTombolHapus(() =>
                                setDietRows((lama) => (lama.length > 1 ? lama.filter((_, j) => j !== i) : lama)),
                            )}
                        </div>
                    ))}
                </div>
            </section>

            {tindakanOpts ? (
                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="mb-3 flex items-center justify-between">
                        <h2 className="text-sm font-semibold">{s.tindakan}</h2>
                        {tombolTambah(() =>
                            setTindakanRows((lama) => [...lama, { kode: '', pelaksana: '', harga: '' }]),
                        )}
                    </div>
                    <div className="space-y-2">
                        {tindakanRows.map((r, i) => (
                            <div key={i} className="flex flex-wrap items-end gap-2">
                                <select
                                    value={r.kode}
                                    onChange={(e) => {
                                        const kode = e.target.value;
                                        const terpilih = tindakanOpts.find((t) => t.kode === kode);
                                        setTindakanRows((lama) =>
                                            lama.map((b, j) =>
                                                j === i
                                                    ? {
                                                          ...b,
                                                          kode,
                                                          harga: terpilih
                                                              ? String(
                                                                    jenis === 'dokter'
                                                                        ? terpilih.tarif_dokter
                                                                        : terpilih.tarif_perawat,
                                                                )
                                                              : b.harga,
                                                      }
                                                    : b,
                                            ),
                                        );
                                    }}
                                    className={`${inputCls} w-64`}
                                    aria-label={s.tindakan}
                                >
                                    <option value="">{s.pilih}</option>
                                    {tindakanOpts.map((t) => (
                                        <option key={t.id} value={t.kode}>
                                            {t.kode} — {t.nama}
                                        </option>
                                    ))}
                                </select>
                                <input
                                    value={r.pelaksana}
                                    onChange={(e) =>
                                        setTindakanRows((lama) =>
                                            lama.map((b, j) => (j === i ? { ...b, pelaksana: e.target.value } : b)),
                                        )
                                    }
                                    placeholder={s.pelaksana}
                                    className={`${inputCls} w-40`}
                                />
                                <input
                                    value={r.harga}
                                    onChange={(e) =>
                                        setTindakanRows((lama) =>
                                            lama.map((b, j) => (j === i ? { ...b, harga: e.target.value } : b)),
                                        )
                                    }
                                    placeholder={s.harga}
                                    inputMode="numeric"
                                    className={`${inputCls} w-32`}
                                />
                                {kotakTombolHapus(() =>
                                    setTindakanRows((lama) =>
                                        lama.length > 1 ? lama.filter((_, j) => j !== i) : lama,
                                    ),
                                )}
                            </div>
                        ))}
                    </div>
                </section>
            ) : null}

            {(icd10Opts || icd9Opts) && (
                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="grid gap-4 sm:grid-cols-2">
                        {icd10Opts ? (
                            <div>
                                <div className="mb-2 flex items-center justify-between">
                                    <h2 className="text-sm font-semibold">{s.icd10}</h2>
                                    {tombolTambah(() => setIcd10Rows((lama) => [...lama, { kode: '', priority: '1' }]))}
                                </div>
                                {icd10Rows.map((r, i) => (
                                    <div key={i} className="mb-2 flex items-end gap-2">
                                        <select
                                            value={r.kode}
                                            onChange={(e) =>
                                                setIcd10Rows((lama) =>
                                                    lama.map((b, j) => (j === i ? { ...b, kode: e.target.value } : b)),
                                                )
                                            }
                                            className={inputCls}
                                            aria-label={s.icd10}
                                        >
                                            <option value="">{s.pilih}</option>
                                            {icd10Opts.map((o) => (
                                                <option key={o.kode} value={o.kode}>
                                                    {o.kode} — {o.nama}
                                                </option>
                                            ))}
                                        </select>
                                        <input
                                            value={r.priority}
                                            onChange={(e) =>
                                                setIcd10Rows((lama) =>
                                                    lama.map((b, j) =>
                                                        j === i ? { ...b, priority: e.target.value } : b,
                                                    ),
                                                )
                                            }
                                            placeholder={s.priority}
                                            className={`${inputCls} w-20`}
                                        />
                                        {kotakTombolHapus(() =>
                                            setIcd10Rows((lama) =>
                                                lama.length > 1 ? lama.filter((_, j) => j !== i) : lama,
                                            ),
                                        )}
                                    </div>
                                ))}
                            </div>
                        ) : null}
                        {icd9Opts ? (
                            <div>
                                <div className="mb-2 flex items-center justify-between">
                                    <h2 className="text-sm font-semibold">{s.icd9}</h2>
                                    {tombolTambah(() => setIcd9Rows((lama) => [...lama, { kode: '' }]))}
                                </div>
                                {icd9Rows.map((r, i) => (
                                    <div key={i} className="mb-2 flex items-end gap-2">
                                        <select
                                            value={r.kode}
                                            onChange={(e) =>
                                                setIcd9Rows((lama) =>
                                                    lama.map((b, j) => (j === i ? { ...b, kode: e.target.value } : b)),
                                                )
                                            }
                                            className={inputCls}
                                            aria-label={s.icd9}
                                        >
                                            <option value="">{s.pilih}</option>
                                            {icd9Opts.map((o) => (
                                                <option key={o.kode} value={o.kode}>
                                                    {o.kode} — {o.nama}
                                                </option>
                                            ))}
                                        </select>
                                        {kotakTombolHapus(() =>
                                            setIcd9Rows((lama) =>
                                                lama.length > 1 ? lama.filter((_, j) => j !== i) : lama,
                                            ),
                                        )}
                                    </div>
                                ))}
                            </div>
                        ) : null}
                    </div>
                </section>
            )}

            {jenis === 'dokter' ? (
                <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <h2 className="mb-3 text-sm font-semibold">{s.odontogram}</h2>
                    <div className="space-y-2 overflow-x-auto pb-1">
                        <div className="flex min-w-max items-center gap-2">
                            <div className="flex gap-1">{barisAtasKanan.map(tombolGigi)}</div>
                            <div className="flex gap-1">{barisAtasKiri.map(tombolGigi)}</div>
                        </div>
                        <div className="flex min-w-max items-center gap-2">
                            <div className="flex gap-1">{barisBawahKanan.map(tombolGigi)}</div>
                            <div className="flex gap-1">{barisBawahKiri.map(tombolGigi)}</div>
                        </div>
                    </div>
                    {gigiAktif && aktif ? (
                        <div className="mt-4 border-t border-stone-200 pt-4 dark:border-stone-800">
                            <div className="mb-3 flex items-center justify-between">
                                <h3 className="text-sm font-semibold">
                                    {s.gigi} {gigiAktif}
                                </h3>
                                <button
                                    type="button"
                                    className={`${btnSecondary} px-2.5 py-1.5 text-xs text-red-600 hover:text-red-700`}
                                    onClick={() => {
                                        setPetaGigi((lama) => {
                                            const baru = { ...lama };
                                            delete baru[gigiAktif];
                                            return baru;
                                        });
                                        setGigiAktif(null);
                                    }}
                                >
                                    <i className="fa-solid fa-trash" aria-hidden="true" /> {s.hapus}
                                </button>
                            </div>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <Field label={s.diagnosis}>
                                    <input
                                        value={aktif.diagnosis}
                                        onChange={(e) => ubahGigi('diagnosis', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.namaDiagnosis}>
                                    <input
                                        value={aktif.diagnosisName}
                                        onChange={(e) => ubahGigi('diagnosisName', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.prosedur}>
                                    <input
                                        value={aktif.procedure}
                                        onChange={(e) => ubahGigi('procedure', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                                <Field label={s.namaProsedur}>
                                    <input
                                        value={aktif.procedureName}
                                        onChange={(e) => ubahGigi('procedureName', e.target.value)}
                                        className={inputCls}
                                    />
                                </Field>
                            </div>
                        </div>
                    ) : null}
                </section>
            ) : null}

            <section className="rounded-lg border border-stone-200 bg-white px-4 py-4 shadow-sm dark:border-stone-800 dark:bg-stone-900">
                <div className="mb-3 flex items-center justify-between">
                    <h2 className="text-sm font-semibold">{s.resep}</h2>
                    {tombolTambah(() =>
                        setObatRows((lama) => [
                            ...lama,
                            { nama_obat: '', jumlah_diberikan: '', instruksi: '', signa: '', satuan_gudang: '' },
                        ]),
                    )}
                </div>
                <div className="space-y-2">
                    {obatRows.map((r, i) => (
                        <div key={i} className="flex flex-wrap items-end gap-2">
                            <input
                                value={r.nama_obat}
                                list="formsoap-saran-obat"
                                autoComplete="off"
                                onChange={(e) => {
                                    const nilai = e.target.value;
                                    const cocok = saranObat.find((o) => o.nama_obat === nilai);
                                    setObatRows((lama) =>
                                        lama.map((b, j) =>
                                            j === i
                                                ? {
                                                      ...b,
                                                      nama_obat: nilai,
                                                      satuan_gudang:
                                                          cocok && !b.satuan_gudang ? cocok.satuan : b.satuan_gudang,
                                                  }
                                                : b,
                                        ),
                                    );
                                    cariObat(nilai);
                                }}
                                placeholder={s.namaObat}
                                className={`${inputCls} w-56`}
                            />
                            <input
                                value={r.jumlah_diberikan}
                                onChange={(e) =>
                                    setObatRows((lama) =>
                                        lama.map((b, j) => (j === i ? { ...b, jumlah_diberikan: e.target.value } : b)),
                                    )
                                }
                                placeholder={s.jumlah}
                                inputMode="numeric"
                                className={`${inputCls} w-24`}
                            />
                            <input
                                value={r.instruksi}
                                onChange={(e) =>
                                    setObatRows((lama) =>
                                        lama.map((b, j) => (j === i ? { ...b, instruksi: e.target.value } : b)),
                                    )
                                }
                                placeholder={s.instruksi}
                                className={`${inputCls} w-36`}
                            />
                            <input
                                value={r.signa}
                                onChange={(e) =>
                                    setObatRows((lama) =>
                                        lama.map((b, j) => (j === i ? { ...b, signa: e.target.value } : b)),
                                    )
                                }
                                placeholder={s.signa}
                                className={`${inputCls} w-24`}
                            />
                            <input
                                value={r.satuan_gudang}
                                onChange={(e) =>
                                    setObatRows((lama) =>
                                        lama.map((b, j) => (j === i ? { ...b, satuan_gudang: e.target.value } : b)),
                                    )
                                }
                                placeholder={s.satuan}
                                className={`${inputCls} w-28`}
                            />
                            {kotakTombolHapus(() =>
                                setObatRows((lama) => (lama.length > 1 ? lama.filter((_, j) => j !== i) : lama)),
                            )}
                        </div>
                    ))}
                </div>
                <datalist id="formsoap-saran-obat">
                    {saranObat.map((o) => (
                        <option key={`${o.kode_obat}-${o.nama_obat}`} value={o.nama_obat} />
                    ))}
                </datalist>
            </section>

            <div className="flex items-center justify-end gap-2">
                <button type="button" className={btnPrimary} onClick={simpan} disabled={mengirim}>
                    {mengirim ? s.menyimpan : s.simpan}
                </button>
            </div>
        </div>
    );
}
