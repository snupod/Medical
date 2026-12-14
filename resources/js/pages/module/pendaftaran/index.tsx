import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { aliranPapan, ambilJson, kirimJson } from '../../../api';
import { enc } from '../../../components/Pelayanan';
import { isi, kamus } from '../../../bahasa';
import {
    btnPrimary,
    btnSecondary,
    Field,
    Flash,
    inputCls,
    ModalHapus,
    NomorHalaman,
    ToastLokal,
    usePintasanMaster,
} from '../../../components/Controls';
import AppLayout from '../../../layouts/AppLayout';
import type { SharedProps } from '../../../types';

interface PasienPilihan {
    id: number;
    nama: string;
    no_rm: string;
    nik: string | null;
    no_bpjs: string | null;
    kodeprovide: string | null;
    verifikasi: number | null;
}

interface Poli {
    id: number;
    nama: string;
    kode: string | null;
    kode_loket: string | null;
}

interface Penjamin {
    id: number;
    nama: string;
}

interface Dokter {
    id: number;
    nama: string;
    namauser: { id: number | null; name: string } | null;
    poli: string | null;
    hari: string;
    jam_mulai: string | null;
    jam_selesai: string | null;
}

interface StatusPapan {
    status_pendaftaran: number | null;
    status_perawat: number | null;
    status_dokter: number | null;
    status_bidan: number | null;
}

interface BarisPapan {
    id: number;
    nomor_rm: string;
    nomor_register: string;
    tanggal_kujungan: string;
    poli_id: number | null;
    dokter_id: number | null;
    antrian: string | null;
    jenis_kunjungan: string | null;
    perawatan: string | null;
    final_hasil: boolean;
    created_at: string | null;
    pasien: { nama: string; no_rm: string; nik: string | null; no_bpjs: string | null } | null;
    poli: { id: number; nama: string; kode: string | null } | null;
    dokter: { id: number; nama: string } | null;
    penjamin: { id: number; nama: string } | null;
    status: StatusPapan;
}

interface RekapDokter {
    dokter: { id: number; nama: string } | null;
    poli: { id: number; nama: string } | null;
    pendaftaran: number;
    menunggu_perawat: number;
    sedang_diperiksa: number;
    dilayani: number;
    no_antrian: string;
    status_periksa: string;
}

interface PapanData {
    pendaftaran: BarisPapan[];
    rekap_dokter: RekapDokter[];
    statistics: {
        total_terdaftar: number;
        jumlah_dokter: number;
        total_pasien: number;
        pasien_selesai: number;
    };
}

interface Balasan<T> {
    success: boolean;
    message: string;
    data: T;
}

const PER_HALAMAN = 10;
const HARI = ['minggu', 'senin', 'selasa', 'rabu', 'kamis', 'jumat', 'sabtu'];

function tanggalHariIni(): string {
    const sekarang = new Date();
    const bulan = String(sekarang.getMonth() + 1).padStart(2, '0');
    const hari = String(sekarang.getDate()).padStart(2, '0');
    return `${sekarang.getFullYear()}-${bulan}-${hari}`;
}

function jamSekarang(): string {
    const sekarang = new Date();
    return `${String(sekarang.getHours()).padStart(2, '0')}:${String(sekarang.getMinutes()).padStart(2, '0')}`;
}

function namaHari(tanggal: string): string {
    const [tahun, bulan, hari] = tanggal.slice(0, 10).split('-').map(Number);
    const hasil = new Date(tahun, bulan - 1, hari);
    if (Number.isNaN(hasil.getTime())) return '';
    return HARI[hasil.getDay()];
}

function formatTanggal(nilai: string, locale: string): string {
    const tanggal = new Date(`${nilai.slice(0, 10)}T00:00:00`);
    if (Number.isNaN(tanggal.getTime())) return nilai;
    return tanggal.toLocaleDateString(locale, { weekday: 'long', day: '2-digit', month: 'long', year: 'numeric' });
}

function inisial(nama: string): string {
    return nama
        .split(' ')
        .map((kata) => kata[0])
        .filter(Boolean)
        .slice(0, 2)
        .join('')
        .toUpperCase();
}

function KartuStatistik({
    label,
    nilai,
    ikon,
    wadahIkon,
    locale,
}: {
    label: string;
    nilai: number;
    ikon: string;
    wadahIkon: string;
    locale: string;
}) {
    return (
        <div className="group rounded-xl border border-stone-200 bg-white p-5 shadow-sm transition-shadow hover:shadow-md dark:border-stone-800 dark:bg-stone-900">
            <div className="flex items-start justify-between gap-3">
                <p className="text-sm text-stone-500">{label}</p>
                <span className={`flex size-10 shrink-0 items-center justify-center rounded-lg ${wadahIkon}`}>
                    <i
                        className={`${ikon} text-lg transition-transform duration-200 group-hover:scale-110`}
                        aria-hidden="true"
                    />
                </span>
            </div>
            <p className="mt-1 text-2xl font-bold">{nilai.toLocaleString(locale)}</p>
        </div>
    );
}

function LencanaStatus({ baris, s }: { baris: BarisPapan; s: (typeof kamus)[keyof typeof kamus] }) {
    const daftar = baris.status.status_pendaftaran ?? 1;
    const perawat = baris.status.status_perawat ?? 0;
    const dokter = baris.status.status_dokter ?? 0;
    const bidan = baris.status.status_bidan ?? 0;

    let label = s.belumHadir;
    let kelas = 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200';
    let ikon = 'fa-hourglass-half';

    if (perawat >= 2 || dokter >= 3 || bidan >= 3) {
        label = s.dilayani;
        kelas = 'bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200';
        ikon = 'fa-circle-check';
    } else if (daftar >= 2) {
        label = s.hadir;
        kelas = 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200';
        ikon = 'fa-user-check';
    }

    return (
        <span className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-medium ${kelas}`}>
            <i className={`fa-solid ${ikon}`} aria-hidden="true" />
            {label}
        </span>
    );
}

function LencanaPeriksa({ rekap, s }: { rekap: RekapDokter; s: (typeof kamus)[keyof typeof kamus] }) {
    return (
        <span
            className={`inline-flex shrink-0 items-center rounded-full px-2 py-0.5 text-[11px] font-medium ${
                rekap.status_periksa === 'sedang memeriksa'
                    ? 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200'
                    : rekap.status_periksa === 'menunggu'
                      ? 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200'
                      : 'bg-stone-100 text-stone-600 dark:bg-stone-800 dark:text-stone-300'
            }`}
        >
            {rekap.status_periksa === 'sedang memeriksa'
                ? s.sedangDiperiksa
                : rekap.status_periksa === 'menunggu'
                  ? s.menungguPerawat
                  : s.kosong}
        </span>
    );
}

export default function Pendaftaran() {
    const { tampilan } = usePage<SharedProps>().props;
    const s = kamus[tampilan.bahasa];
    const locale = tampilan.bahasa === 'en' ? 'en-US' : 'id-ID';

    const [filterTanggal, setFilterTanggal] = useState(tanggalHariIni());
    const [papan, setPapan] = useState<PapanData>({
        pendaftaran: [],
        rekap_dokter: [],
        statistics: { total_terdaftar: 0, jumlah_dokter: 0, total_pasien: 0, pasien_selesai: 0 },
    });
    const [memuat, setMemuat] = useState(true);
    const [aliranHidup, setAliranHidup] = useState(false);
    const [kataCari, setKataCari] = useState('');
    const [halaman, setHalaman] = useState(1);
    const [perHalaman, setPerHalaman] = useState(PER_HALAMAN);
    const refCari = useRef<HTMLInputElement>(null);
    const [toast, setToast] = useState<{ pesan: string; jenis: 'sukses' | 'galat'; kunci: number } | null>(null);

    const [poli, setPoli] = useState<Poli[]>([]);
    const [penjamin, setPenjamin] = useState<Penjamin[]>([]);

    const [formTerbuka, setFormTerbuka] = useState(false);
    const [pasienTerpilih, setPasienTerpilih] = useState<PasienPilihan | null>(null);
    const [kataPasien, setKataPasien] = useState('');
    const [hasilPasien, setHasilPasien] = useState<PasienPilihan[]>([]);
    const [memuatPasien, setMemuatPasien] = useState(false);
    const [poliId, setPoliId] = useState('');
    const [dokterId, setDokterId] = useState('');
    const [penjaminId, setPenjaminId] = useState('');
    const [jenisKunjungan, setJenisKunjungan] = useState('sakit');
    const [perawatan, setPerawatan] = useState('rawat_jalan');
    const [tanggal, setTanggal] = useState(tanggalHariIni());
    const [jam, setJam] = useState(jamSekarang());
    const [daftarDokter, setDaftarDokter] = useState<Dokter[]>([]);
    const [memuatDokter, setMemuatDokter] = useState(false);
    const [mengirim, setMengirim] = useState(false);
    const [tujuanBaru, setTujuanBaru] = useState<string | null>(null);
    const [galatForm, setGalatForm] = useState('');

    const [barisHadir, setBarisHadir] = useState<BarisPapan | null>(null);
    const [barisBatal, setBarisBatal] = useState<BarisPapan | null>(null);
    const [barisDokter, setBarisDokter] = useState<BarisPapan | null>(null);
    const [dokterBaru, setDokterBaru] = useState('');
    const [daftarDokterGanti, setDaftarDokterGanti] = useState<Dokter[]>([]);
    const [memproses, setMemproses] = useState(false);
    const [rekapTerpilih, setRekapTerpilih] = useState<RekapDokter | null>(null);

    const tampilToast = (pesan: string, jenis: 'sukses' | 'galat') => setToast({ pesan, jenis, kunci: Date.now() });

    const muatPapan = async (tanggalPapan: string, diam = false) => {
        if (!diam) setMemuat(true);
        try {
            const balasan = await ambilJson<{ success: boolean; data: PapanData }>(
                `/api/pendaftaran/data?tanggal=${encodeURIComponent(tanggalPapan)}`,
            );
            setPapan(balasan.data);
            if (!diam) setHalaman(1);
        } catch (galat) {
            tampilToast(galat instanceof Error ? galat.message : s.galatMuat, 'galat');
        } finally {
            if (!diam) setMemuat(false);
        }
    };

    useEffect(() => {
        void muatPapan(filterTanggal);
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [filterTanggal]);

    // Aliran realtime: papan hanya dimuat ulang saat server mengumumkan perubahan tanggal
    // ini; sambung ulang pertama dilewati karena muatan awal sudah berjalan. Ledakan
    // pengumuman digabung menjadi satu muat ulang diam 300ms kemudian.
    useEffect(() => {
        let timer: number | null = null;
        let sambungPertama = true;
        const tutup = aliranPapan(
            filterTanggal,
            (perubahan) => {
                if (perubahan.tanggal && perubahan.tanggal !== filterTanggal) return;
                if (perubahan.jenis === 'sambung') {
                    if (sambungPertama) {
                        sambungPertama = false;
                        return;
                    }
                }
                if (timer !== null) return;
                timer = window.setTimeout(() => {
                    timer = null;
                    void muatPapan(filterTanggal, true);
                }, 300);
            },
            setAliranHidup,
        );
        return () => {
            if (timer !== null) window.clearTimeout(timer);
            tutup();
            setAliranHidup(false);
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [filterTanggal]);

    useEffect(() => {
        let aktif = true;
        void (async () => {
            try {
                const [daftarPoli, daftarPenjamin] = await Promise.all([
                    ambilJson<{ success: boolean; data: Poli[] }>('/api/master/poli'),
                    ambilJson<{ success: boolean; data: Penjamin[] }>('/api/master/penjamin'),
                ]);
                if (!aktif) return;
                setPoli(daftarPoli.data);
                setPenjamin(daftarPenjamin.data);
            } catch {
                if (aktif) tampilToast(s.galatMuat, 'galat');
            }
        })();
        return () => {
            aktif = false;
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    useEffect(() => {
        if (!formTerbuka) return;
        let aktif = true;
        setMemuatPasien(true);
        const timer = window.setTimeout(() => {
            void (async () => {
                try {
                    const balasan = await ambilJson<{ success: boolean; data: PasienPilihan[] }>(
                        `/api/master/pasien/search?search=${encodeURIComponent(kataPasien.trim())}&limit=20`,
                    );
                    if (aktif) setHasilPasien(balasan.data);
                } catch {
                    if (aktif) setHasilPasien([]);
                } finally {
                    if (aktif) setMemuatPasien(false);
                }
            })();
        }, 300);
        return () => {
            aktif = false;
            window.clearTimeout(timer);
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [kataPasien, formTerbuka]);

    useEffect(() => {
        setDokterId('');
        if (!formTerbuka || !poliId || !tanggal || !jam) {
            setDaftarDokter([]);
            return;
        }
        let aktif = true;
        setMemuatDokter(true);
        void (async () => {
            try {
                const balasan = await kirimJson<{ success: boolean; data: Dokter[] }>('/api/master/dokter/by-poli', {
                    poli_id: Number(poliId),
                    hari: namaHari(tanggal),
                    jam,
                });
                if (aktif) setDaftarDokter(balasan.data);
            } catch {
                if (aktif) setDaftarDokter([]);
            } finally {
                if (aktif) setMemuatDokter(false);
            }
        })();
        return () => {
            aktif = false;
        };
    }, [formTerbuka, poliId, tanggal, jam]);

    usePintasanMaster({
        onTambah: () => bukaForm(),
        onEscape: () => {
            setFormTerbuka(false);
            setBarisHadir(null);
            setBarisBatal(null);
            setBarisDokter(null);
            setRekapTerpilih(null);
        },
        refCari,
    });

    function bukaForm() {
        setPasienTerpilih(null);
        setKataPasien('');
        setDokterId('');
        setGalatForm('');
        setTanggal(filterTanggal);
        setJam(jamSekarang());
        setFormTerbuka(true);
    }

    const penjaminTerpilih = penjamin.find((p) => String(p.id) === penjaminId);
    const bpjs = penjaminTerpilih?.nama.toLowerCase().includes('bpjs') ?? false;
    const dataBpjsKurang =
        bpjs && Boolean(pasienTerpilih) && (!pasienTerpilih?.no_bpjs || !pasienTerpilih?.kodeprovide);

    const kirimPendaftaran = async () => {
        setGalatForm('');
        if (!pasienTerpilih || !poliId || !dokterId || !penjaminId || !tanggal || !jam) {
            setGalatForm(s.lengkapiField);
            return;
        }
        if (dataBpjsKurang) {
            setGalatForm(s.lengkapiBpjsDulu);
            return;
        }

        setMengirim(true);
        try {
            const balasan = await kirimJson<Balasan<{ nomor_register: string; antrian: string; tujuan: string }>>(
                '/api/pendaftaran',
                {
                    pasien_id: pasienTerpilih.id,
                    poli_id: Number(poliId),
                    dokter_id: Number(dokterId),
                    penjamin_id: Number(penjaminId),
                    jenis_kunjungan: jenisKunjungan,
                    perawatan,
                    tanggal,
                    jam,
                    pasien_info_nama: pasienTerpilih.nama,
                    pasien_info_no_rm: pasienTerpilih.no_rm,
                },
            );
            tampilToast(
                `${balasan.message} ${isi(s.antrianRegister, {
                    antrian: balasan.data.antrian,
                    register: balasan.data.nomor_register,
                })}`,
                'sukses',
            );
            setFormTerbuka(false);
            setPasienTerpilih(null);
            setTujuanBaru(balasan.data.tujuan && balasan.data.tujuan !== '/pendaftaran' ? balasan.data.tujuan : null);
            if (tanggal === filterTanggal) void muatPapan(filterTanggal);
        } catch (galat) {
            setGalatForm(galat instanceof Error ? galat.message : s.galatMuat);
        } finally {
            setMengirim(false);
        }
    };

    const lakukanHadir = async () => {
        if (!barisHadir) return;
        setMemproses(true);
        try {
            const balasan = await kirimJson<{ success: boolean; message: string }>('/api/pendaftaran/hadir', {
                hadirid_delete: barisHadir.id,
            });
            tampilToast(balasan.message, 'sukses');
            setBarisHadir(null);
            await muatPapan(filterTanggal);
        } catch (galat) {
            tampilToast(galat instanceof Error ? galat.message : s.galatMuat, 'galat');
        } finally {
            setMemproses(false);
        }
    };

    const lakukanBatal = async () => {
        if (!barisBatal) return;
        setMemproses(true);
        try {
            const balasan = await kirimJson<{ success: boolean; message: string }>('/api/pendaftaran/batal', {
                batalid_delete: barisBatal.id,
            });
            tampilToast(balasan.message, 'sukses');
            setBarisBatal(null);
            await muatPapan(filterTanggal);
        } catch (galat) {
            tampilToast(galat instanceof Error ? galat.message : s.galatMuat, 'galat');
        } finally {
            setMemproses(false);
        }
    };

    const bukaUbahDokter = async (baris: BarisPapan) => {
        setBarisDokter(baris);
        setDokterBaru('');
        setDaftarDokterGanti([]);
        const waktu = baris.tanggal_kujungan.slice(11, 16) || jamSekarang();
        try {
            const balasan = await kirimJson<{ success: boolean; data: Dokter[] }>('/api/master/dokter/by-poli', {
                poli_id: baris.poli_id,
                hari: namaHari(baris.tanggal_kujungan),
                jam: waktu,
            });
            setDaftarDokterGanti(balasan.data);
        } catch (galat) {
            tampilToast(galat instanceof Error ? galat.message : s.galatMuat, 'galat');
        }
    };

    const lakukanUbahDokter = async () => {
        if (!barisDokter || !dokterBaru) return;
        setMemproses(true);
        try {
            const balasan = await kirimJson<{ success: boolean; message: string }>('/api/pendaftaran/dokter/update', {
                rubahdokter_id: barisDokter.id,
                dokter_id_update: Number(dokterBaru),
            });
            tampilToast(balasan.message, 'sukses');
            setBarisDokter(null);
            await muatPapan(filterTanggal);
        } catch (galat) {
            tampilToast(galat instanceof Error ? galat.message : s.galatMuat, 'galat');
        } finally {
            setMemproses(false);
        }
    };

    const kata = kataCari.trim().toLowerCase();
    const tersaring = papan.pendaftaran.filter((baris) => {
        if (!kata) return true;
        return [baris.pasien?.nama, baris.nomor_rm, baris.nomor_register, baris.antrian]
            .filter(Boolean)
            .some((nilai) => String(nilai).toLowerCase().includes(kata));
    });
    const totalHalaman = Math.max(1, Math.ceil(tersaring.length / perHalaman));
    const halamanAktif = Math.min(halaman, totalHalaman);
    const barisTampil = tersaring.slice((halamanAktif - 1) * perHalaman, halamanAktif * perHalaman);
    const pasienDokterTerpilih = rekapTerpilih?.dokter
        ? papan.pendaftaran.filter((baris) => baris.dokter_id === rekapTerpilih.dokter?.id)
        : [];

    return (
        <AppLayout>
            <Flash />
            {toast ? (
                <ToastLokal
                    pesan={toast.pesan}
                    jenis={toast.jenis}
                    kunci={toast.kunci}
                    labelTutup={s.galatTutup}
                    onTutup={() => setToast(null)}
                />
            ) : null}

            <div className="flex flex-wrap items-end justify-between gap-3">
                <div>
                    <h1 className="mt-2 text-2xl font-bold">{s.pendaftaran}</h1>
                    <p className="mt-1 flex items-center gap-2 text-sm text-stone-500">
                        {formatTanggal(filterTanggal, locale)}
                        <span
                            className={`inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-[11px] font-medium ${
                                aliranHidup
                                    ? 'bg-emerald-50 text-emerald-700 dark:bg-emerald-950/40 dark:text-emerald-300'
                                    : 'bg-stone-100 text-stone-500 dark:bg-stone-800 dark:text-stone-400'
                            }`}
                        >
                            <span
                                className={`size-1.5 rounded-full ${
                                    aliranHidup ? 'animate-pulse bg-emerald-500' : 'bg-stone-400'
                                }`}
                            />
                            {aliranHidup ? s.papanLangsung : s.papanTerputus}
                        </span>
                    </p>
                </div>
                <div className="flex flex-wrap items-center gap-2">
                    <button type="button" className={btnPrimary} onClick={bukaForm}>
                        <i className="fa-solid fa-clipboard-user" aria-hidden="true" />
                        {s.pendaftaranBaru}
                    </button>
                </div>
            </div>

            {tujuanBaru ? (
                <div className="mt-4 flex flex-wrap items-center gap-3 rounded-lg border border-teal-200 bg-teal-50 px-4 py-3 dark:border-teal-900 dark:bg-teal-950/30">
                    <i className="fa-solid fa-bed-pulse text-teal-700 dark:text-teal-300" aria-hidden="true" />
                    <p className="text-sm font-medium">{s.tujuanPerawatan}</p>
                    <Link href={tujuanBaru} className={btnPrimary}>
                        <i className="fa-solid fa-arrow-up-right-from-square" aria-hidden="true" />
                        {s.bukaTujuan}
                    </Link>
                    <button
                        type="button"
                        onClick={() => setTujuanBaru(null)}
                        aria-label={s.tutup}
                        className="ml-auto cursor-pointer rounded-md p-1 text-stone-400 hover:bg-white/70 hover:text-stone-700 dark:hover:bg-stone-800"
                    >
                        <i className="fa-solid fa-xmark" aria-hidden="true" />
                    </button>
                </div>
            ) : null}

            <div className="mt-4 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <KartuStatistik
                    label={s.totalTerdaftar}
                    nilai={papan.statistics.total_terdaftar}
                    ikon="fa-solid fa-clipboard-list"
                    wadahIkon="bg-teal-50 text-teal-700 dark:bg-teal-900/40 dark:text-teal-200"
                    locale={locale}
                />
                <KartuStatistik
                    label={s.dokterPraktik}
                    nilai={papan.statistics.jumlah_dokter}
                    ikon="fa-solid fa-user-doctor"
                    wadahIkon="bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200"
                    locale={locale}
                />
                <KartuStatistik
                    label={s.pasienHadir}
                    nilai={papan.statistics.total_pasien}
                    ikon="fa-solid fa-user-check"
                    wadahIkon="bg-blue-50 text-blue-700 dark:bg-blue-900/40 dark:text-blue-200"
                    locale={locale}
                />
                <KartuStatistik
                    label={s.pasienSelesai}
                    nilai={papan.statistics.pasien_selesai}
                    ikon="fa-solid fa-flag-checkered"
                    wadahIkon="bg-emerald-50 text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200"
                    locale={locale}
                />
            </div>

            <div className="mt-4 grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_24rem]">
                <section className="overflow-x-auto rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900">
                    <div className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                        <div className="relative w-full max-w-sm">
                            <i
                                className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-stone-400 text-base"
                                aria-hidden="true"
                            />
                            <input
                                ref={refCari}
                                value={kataCari}
                                onChange={(e) => {
                                    setKataCari(e.target.value);
                                    setHalaman(1);
                                }}
                                placeholder={s.cariPendaftaran}
                                aria-label={s.cariPendaftaran}
                                className={inputCls}
                                style={{ paddingLeft: '2.25rem', paddingRight: kataCari ? '2rem' : undefined }}
                            />
                            {kataCari ? (
                                <button
                                    type="button"
                                    onClick={() => {
                                        setKataCari('');
                                        setHalaman(1);
                                    }}
                                    aria-label={s.tutup}
                                    title={s.tutup}
                                    className="absolute top-1/2 right-2 -translate-y-1/2 cursor-pointer rounded p-0.5 text-stone-400 hover:text-stone-700 dark:hover:text-stone-200"
                                >
                                    <i className="fa-solid fa-xmark" aria-hidden="true" />
                                </button>
                            ) : null}
                        </div>
                        <label className="flex items-center gap-2 text-xs font-medium whitespace-nowrap text-stone-500">
                            {s.tanggal}
                            <input
                                type="date"
                                value={filterTanggal}
                                onChange={(e) => setFilterTanggal(e.target.value || tanggalHariIni())}
                                aria-label={s.tanggal}
                                className={`${inputCls} w-auto`}
                            />
                        </label>
                        <label className="flex items-center gap-2 text-xs font-medium whitespace-nowrap text-stone-500">
                            {s.barisPerHalaman}
                            <select
                                value={perHalaman}
                                onChange={(e) => {
                                    setPerHalaman(Number(e.target.value));
                                    setHalaman(1);
                                }}
                                aria-label={s.barisPerHalaman}
                                className={`${inputCls} w-auto`}
                            >
                                {[10, 25, 50, 100].map((n) => (
                                    <option key={n} value={n}>
                                        {n}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <span className="ml-auto shrink-0 text-xs text-stone-500">
                            {isi(s.jumlahData, { n: tersaring.length })}
                        </span>
                    </div>
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                            <tr>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.pasien}
                                </th>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.nomorRegister}
                                </th>
                                <th className="px-4 py-3 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.antrian}
                                </th>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.poli}
                                </th>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.dokter}
                                </th>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.penjamin}
                                </th>
                                <th className="px-4 py-3 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.status}
                                </th>
                                <th className="px-4 py-3 text-right text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                    {s.aksi}
                                </th>
                            </tr>
                        </thead>
                        <tbody className="[&>tr:nth-child(even)]:bg-stone-50/60 dark:[&>tr:nth-child(even)]:bg-stone-800/40">
                            {barisTampil.map((baris) => (
                                <tr
                                    key={baris.id}
                                    className="border-b border-stone-100 transition-colors last:border-0 hover:bg-stone-100/80 dark:border-stone-800 dark:hover:bg-stone-800/70"
                                >
                                    <td className="px-4 py-3">
                                        <div className="flex items-center gap-2.5">
                                            <span className="flex size-9 shrink-0 items-center justify-center rounded-full bg-teal-700 text-[11px] font-bold text-white">
                                                {inisial(baris.pasien?.nama ?? '?')}
                                            </span>
                                            <div className="min-w-0">
                                                <p className="truncate font-medium text-stone-900 dark:text-stone-100">
                                                    {baris.pasien?.nama ?? '—'}
                                                </p>
                                                <p className="truncate font-mono text-xs text-stone-500">
                                                    {baris.nomor_rm}
                                                </p>
                                            </div>
                                        </div>
                                    </td>
                                    <td className="px-4 py-3 font-mono text-xs whitespace-nowrap">
                                        {baris.nomor_register}
                                    </td>
                                    <td className="px-4 py-3 text-center">
                                        <span className="inline-flex min-w-10 items-center justify-center rounded-md bg-gradient-to-r from-teal-600 to-cyan-600 px-2 py-1 font-mono text-xs font-bold text-white shadow-sm">
                                            {baris.antrian || '—'}
                                        </span>
                                    </td>
                                    <td className="px-4 py-3 whitespace-nowrap">
                                        <p>{baris.poli?.nama ?? '—'}</p>
                                        {baris.poli ? (
                                            <p className="text-xs text-stone-500">
                                                {poli.find((p) => p.id === baris.poli?.id)?.kode_loket ?? '—'}
                                            </p>
                                        ) : null}
                                    </td>
                                    <td className="px-4 py-3 whitespace-nowrap">{baris.dokter?.nama ?? '—'}</td>
                                    <td className="px-4 py-3 whitespace-nowrap">{baris.penjamin?.nama ?? '—'}</td>
                                    <td className="px-4 py-3 whitespace-nowrap">
                                        <LencanaStatus baris={baris} s={s} />
                                    </td>
                                    <td className="px-4 py-3 text-right whitespace-nowrap">
                                        <div className="flex justify-end gap-1.5">
                                            {(baris.status.status_pendaftaran ?? 1) < 2 ? (
                                                <button
                                                    type="button"
                                                    onClick={() => setBarisHadir(baris)}
                                                    title={s.tandaiHadir}
                                                    aria-label={s.tandaiHadir}
                                                    className="inline-flex cursor-pointer items-center justify-center rounded-md bg-emerald-600 px-2.5 py-1.5 text-xs font-medium text-white shadow-sm hover:bg-emerald-700"
                                                >
                                                    <i className="fa-solid fa-check" aria-hidden="true" />
                                                </button>
                                            ) : (
                                                <Link
                                                    href={
                                                        (baris.status.status_perawat ?? 0) < 2
                                                            ? `/pelayanan/so-perawat/${enc(baris.nomor_register)}`
                                                            : baris.poli?.kode === 'K'
                                                              ? `/pelayanan/soap-bidan/${enc(baris.nomor_register)}`
                                                              : `/pelayanan/soap-dokter/${enc(baris.nomor_register)}`
                                                    }
                                                    title={s.periksa}
                                                    aria-label={s.periksa}
                                                    className="inline-flex cursor-pointer items-center justify-center rounded-md bg-teal-600 px-2.5 py-1.5 text-xs font-medium text-white shadow-sm hover:bg-teal-700"
                                                >
                                                    <i className="fa-solid fa-stethoscope" aria-hidden="true" />
                                                </Link>
                                            )}
                                            <button
                                                type="button"
                                                onClick={() => void bukaUbahDokter(baris)}
                                                title={s.ubahDokter}
                                                aria-label={s.ubahDokter}
                                                className="inline-flex cursor-pointer items-center justify-center rounded-md border border-stone-300 bg-white px-2.5 py-1.5 text-xs font-medium text-stone-700 shadow-sm hover:bg-stone-50 dark:border-stone-700 dark:bg-stone-800 dark:text-stone-200 dark:hover:bg-stone-700"
                                            >
                                                <i className="fa-solid fa-user-pen" aria-hidden="true" />
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => setBarisBatal(baris)}
                                                title={s.batalkan}
                                                aria-label={s.batalkan}
                                                className="inline-flex cursor-pointer items-center justify-center rounded-md border border-red-200 bg-red-50 px-2.5 py-1.5 text-xs font-medium text-red-700 shadow-sm hover:bg-red-100 dark:border-red-900/60 dark:bg-red-950/40 dark:text-red-300 dark:hover:bg-red-950/70"
                                            >
                                                <i className="fa-solid fa-ban" aria-hidden="true" />
                                            </button>
                                        </div>
                                    </td>
                                </tr>
                            ))}
                            {barisTampil.length === 0 ? (
                                <tr>
                                    <td colSpan={8} className="px-4 py-10 text-center text-stone-500">
                                        <i
                                            className="fa-solid fa-calendar-xmark mb-3 block text-stone-300 text-4xl dark:text-stone-600"
                                            aria-hidden="true"
                                        />
                                        {memuat ? s.memuat : s.tidakAdaKunjungan}
                                    </td>
                                </tr>
                            ) : null}
                        </tbody>
                    </table>
                    <div className="flex flex-wrap items-center justify-between gap-2 border-t border-stone-200 px-4 py-3 text-sm text-stone-600 dark:border-stone-800 dark:text-stone-300">
                        <span>
                            {isi(s.halamanDari, {
                                a: halamanAktif,
                                b: totalHalaman,
                                n: tersaring.length,
                            })}
                        </span>
                        <span className="flex gap-1.5">
                            <NomorHalaman aktif={halamanAktif} total={totalHalaman} onPilih={setHalaman} />
                        </span>
                    </div>
                </section>

                <section className="overflow-hidden rounded-lg border border-stone-200 bg-white shadow-sm dark:border-stone-800 dark:bg-stone-900 xl:sticky xl:top-4 xl:max-h-[calc(100vh-2rem)] xl:overflow-y-auto">
                    <div className="border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                        <h2 className="flex items-center gap-2 text-sm font-semibold">
                            <i className="fa-solid fa-user-doctor text-teal-600" aria-hidden="true" />
                            {s.rekapDokter}
                        </h2>
                    </div>
                    {papan.rekap_dokter.length === 0 ? (
                        <p className="px-4 py-8 text-center text-sm text-stone-500">{s.tidakAdaKunjungan}</p>
                    ) : (
                        <ul className="divide-y divide-stone-100 dark:divide-stone-800">
                            {papan.rekap_dokter.map((rekap, i) => (
                                <li key={`${rekap.dokter?.id ?? 0}-${i}`}>
                                    <button
                                        type="button"
                                        onClick={() => setRekapTerpilih(rekap)}
                                        title={s.detailDokter}
                                        aria-label={`${s.detailDokter}: ${rekap.dokter?.nama ?? ''}`}
                                        className="block w-full cursor-pointer px-4 py-3 text-left transition-colors hover:bg-stone-50 dark:hover:bg-stone-800/60"
                                    >
                                        <div className="flex items-start justify-between gap-2">
                                            <div className="min-w-0">
                                                <p className="truncate text-sm font-medium">
                                                    {rekap.dokter?.nama ?? '—'}
                                                </p>
                                                <p className="truncate text-xs text-stone-500">
                                                    {rekap.poli?.nama ?? '—'}
                                                    {rekap.no_antrian ? ` · ${s.antrian} ${rekap.no_antrian}` : ''}
                                                </p>
                                            </div>
                                            <LencanaPeriksa rekap={rekap} s={s} />
                                        </div>
                                        <div className="mt-2 grid grid-cols-4 gap-2 text-center">
                                            {(
                                                [
                                                    [s.totalTerdaftar, rekap.pendaftaran],
                                                    [s.menungguPerawat, rekap.menunggu_perawat],
                                                    [s.sedangDiperiksa, rekap.sedang_diperiksa],
                                                    [s.dilayani, rekap.dilayani],
                                                ] as [string, number][]
                                            ).map(([label, nilai]) => (
                                                <div
                                                    key={label}
                                                    className="rounded-md bg-stone-50 px-1 py-1.5 dark:bg-stone-800"
                                                >
                                                    <p className="text-sm font-bold">{nilai}</p>
                                                    <p className="truncate text-[10px] text-stone-500">{label}</p>
                                                </div>
                                            ))}
                                        </div>
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>

            {rekapTerpilih ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setRekapTerpilih(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.detailDokter}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-2xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.detailDokter}</h2>
                            <button
                                type="button"
                                onClick={() => setRekapTerpilih(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>

                        <div className="min-h-0 flex-1 overflow-y-auto px-5 py-4">
                            <div className="flex items-start justify-between gap-2">
                                <div className="min-w-0">
                                    <p className="font-semibold">{rekapTerpilih.dokter?.nama ?? '—'}</p>
                                    <p className="text-sm text-stone-500">
                                        {rekapTerpilih.poli?.nama ?? '—'} · {s.antrian}{' '}
                                        {rekapTerpilih.no_antrian || '—'}
                                    </p>
                                </div>
                                <LencanaPeriksa rekap={rekapTerpilih} s={s} />
                            </div>

                            <div className="mt-3 grid grid-cols-4 gap-2 text-center">
                                {(
                                    [
                                        [s.totalTerdaftar, rekapTerpilih.pendaftaran],
                                        [s.menungguPerawat, rekapTerpilih.menunggu_perawat],
                                        [s.sedangDiperiksa, rekapTerpilih.sedang_diperiksa],
                                        [s.dilayani, rekapTerpilih.dilayani],
                                    ] as [string, number][]
                                ).map(([label, nilai]) => (
                                    <div key={label} className="rounded-md bg-stone-50 px-1 py-2 dark:bg-stone-800">
                                        <p className="text-base font-bold">{nilai}</p>
                                        <p className="truncate text-[11px] text-stone-500">{label}</p>
                                    </div>
                                ))}
                            </div>

                            <h3 className="mt-5 mb-2 text-sm font-semibold">
                                {s.pasien} ({pasienDokterTerpilih.length})
                            </h3>
                            <div className="overflow-x-auto rounded-lg border border-stone-200 dark:border-stone-800">
                                <table className="w-full text-left text-sm">
                                    <thead className="border-b border-stone-200 bg-stone-50 text-stone-600 dark:border-stone-800 dark:bg-stone-800 dark:text-stone-300">
                                        <tr>
                                            <th className="px-3 py-2.5 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                                {s.pasien}
                                            </th>
                                            <th className="px-3 py-2.5 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                                {s.nomorRegister}
                                            </th>
                                            <th className="px-3 py-2.5 text-center text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                                {s.antrian}
                                            </th>
                                            <th className="px-3 py-2.5 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                                {s.penjamin}
                                            </th>
                                            <th className="px-3 py-2.5 text-xs font-semibold tracking-wider text-stone-500 uppercase dark:text-stone-400">
                                                {s.status}
                                            </th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {pasienDokterTerpilih.map((baris) => (
                                            <tr
                                                key={baris.id}
                                                className="border-b border-stone-100 last:border-0 dark:border-stone-800"
                                            >
                                                <td className="px-3 py-2.5">
                                                    <p className="font-medium whitespace-nowrap">
                                                        {baris.pasien?.nama ?? '—'}
                                                    </p>
                                                    <p className="font-mono text-xs text-stone-500">{baris.nomor_rm}</p>
                                                </td>
                                                <td className="px-3 py-2.5 font-mono text-xs whitespace-nowrap">
                                                    {baris.nomor_register}
                                                </td>
                                                <td className="px-3 py-2.5 text-center">
                                                    <span className="inline-flex min-w-10 items-center justify-center rounded-md bg-gradient-to-r from-teal-600 to-cyan-600 px-2 py-1 font-mono text-xs font-bold text-white shadow-sm">
                                                        {baris.antrian || '—'}
                                                    </span>
                                                </td>
                                                <td className="px-3 py-2.5 whitespace-nowrap">
                                                    {baris.penjamin?.nama ?? '—'}
                                                </td>
                                                <td className="px-3 py-2.5 whitespace-nowrap">
                                                    <LencanaStatus baris={baris} s={s} />
                                                </td>
                                            </tr>
                                        ))}
                                        {pasienDokterTerpilih.length === 0 ? (
                                            <tr>
                                                <td colSpan={5} className="px-3 py-8 text-center text-stone-500">
                                                    {s.tidakAdaKunjungan}
                                                </td>
                                            </tr>
                                        ) : null}
                                    </tbody>
                                </table>
                            </div>
                        </div>

                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnSecondary} onClick={() => setRekapTerpilih(null)}>
                                {s.tutup}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}

            {formTerbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setFormTerbuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.pendaftaranBaru}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-3xl flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.pendaftaranBaru}</h2>
                            <button
                                type="button"
                                onClick={() => setFormTerbuka(false)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>

                        <div className="min-h-0 flex-1 space-y-6 overflow-y-auto px-5 py-4">
                            <section>
                                <h3 className="mb-3 flex items-center gap-2 text-sm font-semibold text-stone-800 dark:text-stone-100">
                                    <i className="fa-solid fa-hospital-user text-teal-600" aria-hidden="true" />
                                    {s.pasien}
                                </h3>
                                {pasienTerpilih ? (
                                    <div className="flex flex-wrap items-center gap-3 rounded-lg border border-teal-200 bg-teal-50/60 px-4 py-3 dark:border-teal-900 dark:bg-teal-950/30">
                                        <span className="flex size-10 shrink-0 items-center justify-center rounded-full bg-teal-700 text-xs font-bold text-white">
                                            {inisial(pasienTerpilih.nama)}
                                        </span>
                                        <div className="min-w-0 flex-1">
                                            <p className="truncate font-medium">{pasienTerpilih.nama}</p>
                                            <p className="text-xs text-stone-500">
                                                {s.nomorRm} {pasienTerpilih.no_rm} · NIK {pasienTerpilih.nik || '—'} ·{' '}
                                                {s.noBpjs} {pasienTerpilih.no_bpjs || '—'}
                                            </p>
                                        </div>
                                        {pasienTerpilih.verifikasi === 2 ? (
                                            <span className="inline-flex items-center gap-1 rounded-full bg-emerald-50 px-2 py-0.5 text-[11px] font-medium text-emerald-700 dark:bg-emerald-900/40 dark:text-emerald-200">
                                                <i className="fa-solid fa-circle-check" aria-hidden="true" />
                                                {s.statusTerverifikasi}
                                            </span>
                                        ) : (
                                            <span className="inline-flex items-center gap-1 rounded-full bg-amber-50 px-2 py-0.5 text-[11px] font-medium text-amber-700 dark:bg-amber-900/40 dark:text-amber-200">
                                                <i className="fa-solid fa-hourglass-half" aria-hidden="true" />
                                                {s.statusBelum}
                                            </span>
                                        )}
                                        <button
                                            type="button"
                                            onClick={() => {
                                                setPasienTerpilih(null);
                                                setKataPasien('');
                                            }}
                                            className="cursor-pointer text-xs font-medium text-teal-700 hover:text-teal-800 dark:text-teal-300"
                                        >
                                            {s.ganti}
                                        </button>
                                    </div>
                                ) : (
                                    <>
                                        <div className="relative">
                                            <i
                                                className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-stone-400 text-base"
                                                aria-hidden="true"
                                            />
                                            <input
                                                value={kataPasien}
                                                onChange={(e) => setKataPasien(e.target.value)}
                                                placeholder={s.cariPasien}
                                                aria-label={s.cariPasien}
                                                className={inputCls}
                                                style={{ paddingLeft: '2.25rem' }}
                                            />
                                        </div>
                                        <div className="mt-2 max-h-52 overflow-y-auto rounded-md border border-stone-200 dark:border-stone-800">
                                            {memuatPasien ? (
                                                <p className="px-3 py-4 text-center text-sm text-stone-500">
                                                    {s.memuat}
                                                </p>
                                            ) : hasilPasien.length === 0 ? (
                                                <p className="px-3 py-4 text-center text-sm text-stone-500">
                                                    {s.belumAdaPasien}
                                                </p>
                                            ) : (
                                                hasilPasien.map((p) => (
                                                    <button
                                                        key={p.id}
                                                        type="button"
                                                        onClick={() => setPasienTerpilih(p)}
                                                        className="flex w-full cursor-pointer items-center gap-3 border-b border-stone-100 px-3 py-2 text-left last:border-0 hover:bg-stone-50 dark:border-stone-800 dark:hover:bg-stone-800"
                                                    >
                                                        <span className="flex size-8 shrink-0 items-center justify-center rounded-full bg-stone-200 text-[10px] font-bold text-stone-700 dark:bg-stone-700 dark:text-stone-200">
                                                            {inisial(p.nama)}
                                                        </span>
                                                        <span className="min-w-0 flex-1">
                                                            <span className="block truncate text-sm font-medium">
                                                                {p.nama}
                                                            </span>
                                                            <span className="block text-xs text-stone-500">
                                                                {p.no_rm} · NIK {p.nik || '—'} · BPJS {p.no_bpjs || '—'}
                                                            </span>
                                                        </span>
                                                        {p.verifikasi === 2 ? (
                                                            <i
                                                                className="fa-solid fa-circle-check text-emerald-600"
                                                                aria-hidden="true"
                                                            />
                                                        ) : (
                                                            <i
                                                                className="fa-solid fa-hourglass-half text-amber-500"
                                                                aria-hidden="true"
                                                            />
                                                        )}
                                                    </button>
                                                ))
                                            )}
                                        </div>
                                        <p className="mt-2 text-xs text-stone-500">
                                            {s.pasienBelumTerdaftar}{' '}
                                            <Link
                                                href="/pasien"
                                                className="font-medium text-teal-700 dark:text-teal-300"
                                            >
                                                {s.tambahDiHalamanPasien}
                                            </Link>
                                        </p>
                                    </>
                                )}
                            </section>

                            <section>
                                <h3 className="mb-3 flex items-center gap-2 text-sm font-semibold text-stone-800 dark:text-stone-100">
                                    <i className="fa-solid fa-clipboard-list text-teal-600" aria-hidden="true" />
                                    {s.kunjunganHariIni}
                                </h3>
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <Field label={s.poli}>
                                        <select
                                            value={poliId}
                                            onChange={(e) => setPoliId(e.target.value)}
                                            className={inputCls}
                                        >
                                            <option value="">{s.pilihPoli}</option>
                                            {poli.map((p) => (
                                                <option key={p.id} value={p.id}>
                                                    {p.nama}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                    <Field label={s.penjamin}>
                                        <select
                                            value={penjaminId}
                                            onChange={(e) => setPenjaminId(e.target.value)}
                                            className={inputCls}
                                        >
                                            <option value="">{s.pilihPenjamin}</option>
                                            {penjamin.map((p) => (
                                                <option key={p.id} value={p.id}>
                                                    {p.nama}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                    <Field label={s.tanggal}>
                                        <input
                                            type="date"
                                            value={tanggal}
                                            onChange={(e) => setTanggal(e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.jam}>
                                        <input
                                            type="time"
                                            value={jam}
                                            onChange={(e) => setJam(e.target.value)}
                                            className={inputCls}
                                        />
                                    </Field>
                                    <Field label={s.dokter}>
                                        <select
                                            value={dokterId}
                                            onChange={(e) => setDokterId(e.target.value)}
                                            disabled={!poliId || !tanggal || !jam || memuatDokter}
                                            className={inputCls}
                                        >
                                            <option value="">
                                                {!poliId || !tanggal || !jam
                                                    ? s.pilihDokterDulu
                                                    : memuatDokter
                                                      ? s.memuat
                                                      : daftarDokter.length === 0
                                                        ? s.tidakAdaDokter
                                                        : s.pilihDokter}
                                            </option>
                                            {daftarDokter.map((d) => (
                                                <option key={d.id} value={d.id}>
                                                    {d.nama}
                                                </option>
                                            ))}
                                        </select>
                                    </Field>
                                    <Field label={s.jenisKunjungan}>
                                        <select
                                            value={jenisKunjungan}
                                            onChange={(e) => setJenisKunjungan(e.target.value)}
                                            className={inputCls}
                                        >
                                            <option value="sakit">{s.sakit}</option>
                                            <option value="sehat">{s.sehat}</option>
                                        </select>
                                    </Field>
                                    <Field label={s.perawatan}>
                                        <select
                                            value={perawatan}
                                            onChange={(e) => setPerawatan(e.target.value)}
                                            className={inputCls}
                                        >
                                            <option value="rawat_jalan">{s.rawatJalan}</option>
                                            <option value="rawat_inap">{s.rawatInap}</option>
                                            <option value="igd">{s.igd}</option>
                                            <option value="promotif_preventif">{s.promotifPreventif}</option>
                                            <option value="ranap_kebidanan">{s.ranapKebidanan}</option>
                                        </select>
                                    </Field>
                                </div>
                                {bpjs && pasienTerpilih ? (
                                    <p
                                        className={`mt-3 rounded-md px-3 py-2 text-xs ${
                                            dataBpjsKurang
                                                ? 'bg-red-50 text-red-700 dark:bg-red-950/40 dark:text-red-300'
                                                : 'bg-emerald-50 text-emerald-700 dark:bg-emerald-950/40 dark:text-emerald-300'
                                        }`}
                                    >
                                        <i
                                            className={`fa-solid ${
                                                dataBpjsKurang ? 'fa-triangle-exclamation' : 'fa-circle-check'
                                            } mr-1.5`}
                                            aria-hidden="true"
                                        />
                                        {dataBpjsKurang
                                            ? s.lengkapiBpjsDulu
                                            : `${s.noBpjs} ${pasienTerpilih.no_bpjs} · ${s.kodeProvide} ${pasienTerpilih.kodeprovide}`}
                                    </p>
                                ) : null}
                                {galatForm ? (
                                    <p className="mt-3 rounded-md bg-red-50 px-3 py-2 text-xs font-medium text-red-700 dark:bg-red-950/40 dark:text-red-300">
                                        {galatForm}
                                    </p>
                                ) : null}
                            </section>
                        </div>

                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button
                                type="button"
                                className={btnPrimary}
                                onClick={() => void kirimPendaftaran()}
                                disabled={mengirim || dataBpjsKurang}
                            >
                                {mengirim ? s.menyimpan : s.simpan}
                            </button>
                            <button type="button" className={btnSecondary} onClick={() => setFormTerbuka(false)}>
                                {s.batal}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}

            {barisHadir ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setBarisHadir(null);
                    }}
                >
                    <div
                        role="alertdialog"
                        aria-modal="true"
                        aria-label={s.tandaiHadir}
                        className="w-full max-w-sm overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h3 className="font-semibold">{s.tandaiHadir}</h3>
                            <button
                                type="button"
                                onClick={() => setBarisHadir(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="px-5 py-4 text-center">
                            <span className="mx-auto flex size-12 items-center justify-center rounded-full bg-emerald-50 text-emerald-600 dark:bg-emerald-950/40 dark:text-emerald-300">
                                <i className="fa-solid fa-user-check text-xl" aria-hidden="true" />
                            </span>
                            <p className="mt-2 text-sm font-medium">{barisHadir.pasien?.nama}</p>
                            <p className="text-xs text-stone-500">
                                {s.antrian} {barisHadir.antrian || '—'} · {barisHadir.poli?.nama || '—'}
                            </p>
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnSecondary} onClick={() => setBarisHadir(null)}>
                                {s.batal}
                            </button>
                            <button
                                type="button"
                                className={btnPrimary}
                                onClick={() => void lakukanHadir()}
                                disabled={memproses}
                            >
                                {memproses ? s.memproses : s.tandaiHadir}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}

            <ModalHapus
                terbuka={barisBatal !== null}
                judul={isi(s.batalkanKunjungan, { nama: barisBatal?.pasien?.nama ?? '' })}
                keterangan={s.hapusKeterangan}
                labelBatal={s.batal}
                labelHapus={s.batalkan}
                onBatal={() => setBarisBatal(null)}
                onYa={() => void lakukanBatal()}
            />

            {barisDokter ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setBarisDokter(null);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.ubahDokter}
                        className="w-full max-w-md overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h3 className="font-semibold">{s.ubahDokter}</h3>
                            <button
                                type="button"
                                onClick={() => setBarisDokter(null)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-xl" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="px-5 py-4">
                            <p className="mb-3 text-sm text-stone-600 dark:text-stone-300">
                                {isi(s.gantiDokterUntuk, { nama: barisDokter.pasien?.nama ?? '' })}
                            </p>
                            <Field label={s.dokter}>
                                <select
                                    value={dokterBaru}
                                    onChange={(e) => setDokterBaru(e.target.value)}
                                    className={inputCls}
                                >
                                    <option value="">
                                        {daftarDokterGanti.length === 0 ? s.tidakAdaDokter : s.pilihDokter}
                                    </option>
                                    {daftarDokterGanti.map((d) => (
                                        <option key={d.id} value={d.id}>
                                            {d.nama}
                                        </option>
                                    ))}
                                </select>
                            </Field>
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnSecondary} onClick={() => setBarisDokter(null)}>
                                {s.batal}
                            </button>
                            <button
                                type="button"
                                className={btnPrimary}
                                onClick={() => void lakukanUbahDokter()}
                                disabled={memproses || !dokterBaru}
                            >
                                {memproses ? s.menyimpan : s.simpan}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}
        </AppLayout>
    );
}
