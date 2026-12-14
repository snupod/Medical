import { Link, router, useForm, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';

import logo from '../assets/logo.png';
import { isi, kamus, type Bahasa } from '../bahasa';
import { btnSecondary } from '../components/Controls';
import type { SharedProps } from '../types';

type IkonNav = string;

interface NavItem {
    label: string;
    labelEn: string;
    href: string;
    izin: string;
    ikon: IkonNav;
}

// Untuk sementara hanya Dasbor yang tampil; menu lain dikembalikan
// satu per satu saat halaman UI-nya dikerjakan.
const NAV: NavItem[] = [
    { label: 'Dasbor', labelEn: 'Dashboard', href: '/dashboard', izin: '', ikon: 'fa-solid fa-grip' },
];

// Pelayanan inti: data pasien dan pendaftaran kunjungan.
const GRUP_PELAYANAN: NavItem[] = [
    {
        label: 'Pasien',
        labelEn: 'Patient',
        href: '/pasien',
        izin: 'pasien.view',
        ikon: 'fa-solid fa-hospital-user',
    },
    {
        label: 'Pendaftaran',
        labelEn: 'Registration',
        href: '/pendaftaran',
        izin: 'pendaftaran.view',
        ikon: 'fa-solid fa-clipboard-user',
    },
    {
        label: 'Dasbor Pelayanan',
        labelEn: 'Service Dashboard',
        href: '/pelayanan',
        izin: 'pelayanan.view',
        ikon: 'fa-solid fa-house-medical',
    },
    {
        label: 'SO Perawat',
        labelEn: 'Nurse SO',
        href: '/pelayanan/so-perawat',
        izin: 'pelayanan.view',
        ikon: 'fa-solid fa-user-nurse',
    },
    {
        label: 'SOAP Dokter',
        labelEn: 'Doctor SOAP',
        href: '/pelayanan/soap-dokter',
        izin: 'pelayanan.view',
        ikon: 'fa-solid fa-user-doctor',
    },
    {
        label: 'SOAP Bidan',
        labelEn: 'Midwife SOAP',
        href: '/pelayanan/soap-bidan',
        izin: 'pelayanan.view',
        ikon: 'fa-solid fa-person-pregnant',
    },
    {
        label: 'Visite',
        labelEn: 'Rounds',
        href: '/visite',
        izin: 'visite.view',
        ikon: 'fa-solid fa-bed-pulse',
    },
    {
        label: 'Triase IGD',
        labelEn: 'ER Triage',
        href: '/igd/triase',
        izin: 'pelayanan.view',
        ikon: 'fa-solid fa-kit-medical',
    },
    {
        label: 'Persalinan',
        labelEn: 'Delivery',
        href: '/obstetri/persalinan',
        izin: 'obstetri.persalinan',
        ikon: 'fa-solid fa-baby',
    },
    {
        label: 'Operasi',
        labelEn: 'Surgery',
        href: '/pelayanan/operasi',
        izin: 'pelayanan.view',
        ikon: 'fa-solid fa-scalpel',
    },
    {
        label: 'SEP BPJS',
        labelEn: 'BPJS SEP',
        href: '/sep',
        izin: 'sep.view',
        ikon: 'fa-solid fa-id-card',
    },
    {
        label: 'Anjungan',
        labelEn: 'Kiosk',
        href: '/anjungan',
        izin: 'pasien.view',
        ikon: 'fa-solid fa-ticket',
    },
    {
        label: 'Satu Sehat',
        labelEn: 'Satu Sehat',
        href: '/integrasi/satu-sehat',
        izin: 'bridging_satusehat.view',
        ikon: 'fa-solid fa-satellite-dish',
    },
    {
        label: 'Jejak Bridging',
        labelEn: 'Bridging Log',
        href: '/integrasi/jejak-bridging',
        izin: 'bridging_satusehat.view',
        ikon: 'fa-solid fa-list-check',
    },
    {
        label: 'Surat Medis',
        labelEn: 'Medical Letters',
        href: '/pelayanan/surat',
        izin: 'surat.view',
        ikon: 'fa-solid fa-file-medical',
    },
    {
        label: 'Audit Bundle',
        labelEn: 'Audit Bundle',
        href: '/keamanan/audit-bundle',
        izin: 'audit_keselamatan.view',
        ikon: 'fa-solid fa-clipboard-check',
    },
];

// Grup Kasir: transaksi, tagihan, billing, dana, dan tutup kas.
const GRUP_KASIR: NavItem[] = [
    {
        label: 'Transaksi Kasir',
        labelEn: 'Cashier Transactions',
        href: '/kasir',
        izin: 'kasir.view',
        ikon: 'fa-solid fa-cash-register',
    },
    {
        label: 'Tagihan',
        labelEn: 'Bills',
        href: '/pembayaran/tagihan',
        izin: 'tagihan.view',
        ikon: 'fa-solid fa-file-invoice-dollar',
    },
    {
        label: 'Billing Gabungan',
        labelEn: 'Combined Billing',
        href: '/billing',
        izin: 'billing.view',
        ikon: 'fa-solid fa-layer-group',
    },
    {
        label: 'Dana Pasien',
        labelEn: 'Patient Funds',
        href: '/dana',
        izin: 'kasir.view',
        ikon: 'fa-solid fa-wallet',
    },
    {
        label: 'Tutup Kas',
        labelEn: 'Close Cash Register',
        href: '/kasir/tutup',
        izin: 'kasir.tutup',
        ikon: 'fa-solid fa-lock',
    },
    {
        label: 'Grouping INA-CBG',
        labelEn: 'INA-CBG Grouping',
        href: '/inacbg/grouping',
        izin: 'inacbg.view',
        ikon: 'fa-solid fa-layer-group',
    },
    {
        label: 'Berkas Klaim',
        labelEn: 'Claim Files',
        href: '/berkas-klaim',
        izin: 'berkas_klaim.view',
        ikon: 'fa-solid fa-folder-open',
    },
];

// Grup Apotek: faktur, resep, stok, stok terbuka, copy resep, dan depo.
const GRUP_APOTEK: NavItem[] = [
    {
        label: 'Apotek',
        labelEn: 'Pharmacy',
        href: '/apotek',
        izin: '',
        ikon: 'fa-solid fa-prescription-bottle-medical',
    },
    {
        label: 'Resep',
        labelEn: 'Prescriptions',
        href: '/apotek/resep',
        izin: 'apotek.view',
        ikon: 'fa-solid fa-file-prescription',
    },
    {
        label: 'Stok Apotek',
        labelEn: 'Pharmacy Stock',
        href: '/apotek/stok-apotek',
        izin: '',
        ikon: 'fa-solid fa-pills',
    },
    {
        label: 'Stok Terbuka BHP',
        labelEn: 'Open-Stock BHP',
        href: '/apotek/stok-bhp',
        izin: '',
        ikon: 'fa-solid fa-box-open',
    },
    {
        label: 'Copy Resep',
        labelEn: 'Prescription Copy',
        href: '/apotek/copy-resep-viewer',
        izin: '',
        ikon: 'fa-solid fa-copy',
    },
    {
        label: 'Depo Farmasi',
        labelEn: 'Pharmacy Depots',
        href: '/depo',
        izin: 'depo.view',
        ikon: 'fa-solid fa-warehouse',
    },
];

// Grup Penunjang: laboratorium, radiologi, dan gizi.
const GRUP_PENUNJANG: NavItem[] = [
    {
        label: 'Laboratorium',
        labelEn: 'Laboratory',
        href: '/pelayanan-penunjang/laboratorium',
        izin: 'lab.hasil_view',
        ikon: 'fa-solid fa-flask',
    },
    {
        label: 'Radiologi',
        labelEn: 'Radiology',
        href: '/pelayanan-penunjang/radiologi',
        izin: 'radiologi.hasil_view',
        ikon: 'fa-solid fa-x-ray',
    },
    {
        label: 'Gizi',
        labelEn: 'Nutrition',
        href: '/gizi',
        izin: 'master_data.view',
        ikon: 'fa-solid fa-utensils',
    },
    {
        label: 'Gizi Balita',
        labelEn: 'Child Nutrition',
        href: '/prog/gizi',
        izin: 'gizi.view',
        ikon: 'fa-solid fa-baby',
    },
];

interface GrupNav {
    kunci: string;
    judul: string;
    judulEn: string;
    items: NavItem[];
}

function itemUmum(label: string, labelEn: string, slug: string, ikon: string): NavItem {
    return { label, labelEn, href: `/datamaster/umum/${slug}`, izin: 'master_data.view', ikon };
}

// Grup SDM: pegawai (dokter, perawat, staff) dan payroll. Lisensi dicatat lewat verifikasi dokter.
const GRUP_SDM: NavItem[] = [
    {
        label: 'Dokter',
        labelEn: 'Doctors',
        href: '/sdm/dokter',
        izin: 'sdm.view',
        ikon: 'fa-solid fa-user-doctor',
    },
    {
        label: 'Perawat',
        labelEn: 'Nurses',
        href: '/sdm/perawat',
        izin: 'sdm.view',
        ikon: 'fa-solid fa-user-nurse',
    },
    {
        label: 'Staff',
        labelEn: 'Staff',
        href: '/sdm/staff',
        izin: 'sdm.view',
        ikon: 'fa-solid fa-id-badge',
    },
    {
        label: 'Payroll & Absensi',
        labelEn: 'Payroll & Attendance',
        href: '/sdm/payroll',
        izin: 'sdm.view',
        ikon: 'fa-solid fa-money-bill-wave',
    },
    {
        label: 'Residensi',
        labelEn: 'Residency',
        href: '/residensi',
        izin: 'residensi.view',
        ikon: 'fa-solid fa-graduation-cap',
    },
    {
        label: 'Penelitian',
        labelEn: 'Research',
        href: '/penelitian',
        izin: 'penelitian.view',
        ikon: 'fa-solid fa-microscope',
    },
];

// Grup Rawat Inap: tempat tidur, admisi, mutasi, tarif, rekonsiliasi.
const GRUP_RAWAT_INAP: NavItem[] = [
    {
        label: 'Tempat Tidur',
        labelEn: 'Beds',
        href: '/rawat-inap/tempat-tidur',
        izin: 'rawat_inap.view',
        ikon: 'fa-solid fa-bed',
    },
    {
        label: 'Admisi',
        labelEn: 'Admission',
        href: '/rawat-inap/admisi',
        izin: 'rawat_inap.view',
        ikon: 'fa-solid fa-bed-pulse',
    },
    {
        label: 'Mutasi Ruang',
        labelEn: 'Room Transfer',
        href: '/rawat-inap/mutasi',
        izin: 'rawat_inap.view',
        ikon: 'fa-solid fa-right-left',
    },
    {
        label: 'Tarif Kamar',
        labelEn: 'Room Tariffs',
        href: '/rawat-inap/tarif-kamar',
        izin: 'rawat_inap.view',
        ikon: 'fa-solid fa-money-bill-wave',
    },
    {
        label: 'Rekonsiliasi Obat',
        labelEn: 'Medication Reconciliation',
        href: '/rawat-inap/rekonsiliasi',
        izin: 'rawat_inap.rekonsiliasi',
        ikon: 'fa-solid fa-pills',
    },
];

// Grup Gudang: stok, permintaan, pengeluaran, pembelian, dan aset.
const GRUP_GUDANG: NavItem[] = [
    {
        label: 'Stok Barang',
        labelEn: 'Item Stock',
        href: '/gudang/stok-barang',
        izin: 'gudang.view',
        ikon: 'fa-solid fa-boxes-stacked',
    },
    {
        label: 'Stok Inventaris',
        labelEn: 'Inventory Stock',
        href: '/gudang/stok-inventaris',
        izin: 'gudang.view',
        ikon: 'fa-solid fa-box-archive',
    },
    {
        label: 'Stok Obat Klinik',
        labelEn: 'Clinic Drug Stock',
        href: '/gudang/stok-obat-klinik',
        izin: 'gudang.view',
        ikon: 'fa-solid fa-pills',
    },
    {
        label: 'Stok Inventaris Klinik',
        labelEn: 'Clinic Inventory Stock',
        href: '/gudang/stok-inventaris-klinik',
        izin: 'gudang.view',
        ikon: 'fa-solid fa-box',
    },
    {
        label: 'Permintaan Barang',
        labelEn: 'Item Requests',
        href: '/gudang/permintaan-barang',
        izin: 'gudang.view',
        ikon: 'fa-solid fa-file-circle-plus',
    },
    {
        label: 'Daftar Permintaan',
        labelEn: 'Request List',
        href: '/gudang/daftar-permintaan-barang',
        izin: 'gudang.view',
        ikon: 'fa-solid fa-inbox',
    },
    {
        label: 'Data Barang Keluar',
        labelEn: 'Goods Issued',
        href: '/gudang/data-barang-keluar',
        izin: 'gudang.view',
        ikon: 'fa-solid fa-truck-fast',
    },
    {
        label: 'Pengeluaran Barang',
        labelEn: 'Goods Outflow',
        href: '/gudang/pengeluaran-barang',
        izin: 'gudang.view',
        ikon: 'fa-solid fa-right-from-bracket',
    },
    {
        label: 'Barang Gudang',
        labelEn: 'Warehouse Items',
        href: '/gudang/barang',
        izin: 'gudang.view',
        ikon: 'fa-solid fa-cubes',
    },
    {
        label: 'Opname',
        labelEn: 'Stock Opname',
        href: '/gudang/opname',
        izin: 'gudang.view',
        ikon: 'fa-solid fa-clipboard-check',
    },
    {
        label: 'Pembelian',
        labelEn: 'Purchases',
        href: '/pembelian',
        izin: 'gudang.view',
        ikon: 'fa-solid fa-cart-shopping',
    },
    {
        label: 'Aset',
        labelEn: 'Assets',
        href: '/aset',
        izin: 'inventory.view',
        ikon: 'fa-solid fa-building',
    },
];

// Grup Layanan Khusus: operasional, ICU/HD, dan layanan penunjang khusus.
const GRUP_LAYANAN_KHUSUS: NavItem[] = [
    {
        label: 'Ruang Layanan Khusus',
        labelEn: 'Special Service Rooms',
        href: '/layanan-khusus',
        izin: 'layanan_khusus.view',
        ikon: 'fa-solid fa-house-medical',
    },
    {
        label: 'CSSD',
        labelEn: 'CSSD',
        href: '/cssd',
        izin: 'cssd.view',
        ikon: 'fa-solid fa-boxes-stacked',
    },
    {
        label: 'Bank Darah',
        labelEn: 'Blood Bank',
        href: '/bank-darah',
        izin: 'bank_darah.view',
        ikon: 'fa-solid fa-droplet',
    },
    {
        label: 'Jenazah',
        labelEn: 'Morgue',
        href: '/jenazah',
        izin: 'jenazah.view',
        ikon: 'fa-solid fa-cross',
    },
    {
        label: 'Ambulance',
        labelEn: 'Ambulance',
        href: '/ambulance',
        izin: 'ambulance.view',
        ikon: 'fa-solid fa-truck-medical',
    },
    {
        label: 'Laundry',
        labelEn: 'Laundry',
        href: '/laundry',
        izin: 'laundry.view',
        ikon: 'fa-solid fa-shirt',
    },
    {
        label: 'ICU',
        labelEn: 'ICU',
        href: '/icu',
        izin: 'layanan_khusus.view',
        ikon: 'fa-solid fa-heart-pulse',
    },
    {
        label: 'HD',
        labelEn: 'HD',
        href: '/hd',
        izin: 'layanan_khusus.view',
        ikon: 'fa-solid fa-droplet',
    },
    {
        label: 'Radioterapi',
        labelEn: 'Radiotherapy',
        href: '/radioterapi',
        izin: 'radioterapi.view',
        ikon: 'fa-solid fa-radiation',
    },
    {
        label: 'Visum Forensik',
        labelEn: 'Forensic Visum',
        href: '/forensik',
        izin: 'forensik.view',
        ikon: 'fa-solid fa-scale-balanced',
    },
    {
        label: 'Transplantasi',
        labelEn: 'Transplantation',
        href: '/transplantasi',
        izin: 'transplantasi.view',
        ikon: 'fa-solid fa-heart',
    },
];

// Grup Data Master: empat sub-grup collapsible (Umum, Medis, Gudang, Aplikasi).
const GRUP_DATA_MASTER: GrupNav[] = [
    {
        kunci: 'dm-umum',
        judul: 'Umum',
        judulEn: 'General',
        items: [
            itemUmum('Agama', 'Religion', 'agama', 'fa-solid fa-hands-praying'),
            itemUmum('Asuransi', 'Insurance', 'asuransi', 'fa-solid fa-shield-halved'),
            itemUmum('Bahasa', 'Language', 'bahasa', 'fa-solid fa-language'),
            itemUmum('Bangsa', 'Nationality', 'bangsa', 'fa-solid fa-earth-asia'),
            itemUmum('Bank', 'Bank', 'bank', 'fa-solid fa-building-columns'),
            itemUmum('Golongan Darah', 'Blood Type', 'golongan-darah', 'fa-solid fa-droplet'),
            itemUmum('Kelamin', 'Gender', 'kelamin', 'fa-solid fa-venus-mars'),
            {
                label: 'Loket Monitor',
                labelEn: 'Monitor Counter',
                href: '/loket',
                izin: 'master_data.umum',
                ikon: 'fa-solid fa-display',
            },
            itemUmum('Pekerjaan', 'Occupation', 'pekerjaan', 'fa-solid fa-briefcase'),
            itemUmum('Pendidikan', 'Education', 'pendidikan', 'fa-solid fa-graduation-cap'),
            itemUmum('Penjamin', 'Guarantor', 'penjamin', 'fa-solid fa-handshake'),
            itemUmum('Pernikahan', 'Marital Status', 'pernikahan', 'fa-solid fa-ring'),
            itemUmum('Suku', 'Ethnicity', 'suku', 'fa-solid fa-people-group'),
        ],
    },
    {
        kunci: 'dm-medis',
        judul: 'Medis',
        judulEn: 'Medical',
        items: [
            {
                label: 'Poli',
                labelEn: 'Poli',
                href: '/datamaster/medis/poli',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-hospital',
            },
            {
                label: 'Ruangan',
                labelEn: 'Wards',
                href: '/rawat-inap/ruangan',
                izin: 'rawat_inap.view',
                ikon: 'fa-solid fa-door-open',
            },
            {
                label: 'Kamar',
                labelEn: 'Rooms',
                href: '/rawat-inap/kamar',
                izin: 'rawat_inap.view',
                ikon: 'fa-solid fa-bed',
            },
            {
                label: 'Tempat Tidur',
                labelEn: 'Beds',
                href: '/rawat-inap/tempat-tidur/kelola',
                izin: 'rawat_inap.view',
                ikon: 'fa-solid fa-bed-pulse',
            },
            {
                label: 'Alergi',
                labelEn: 'Allergy',
                href: '/datamaster/medis/alergi',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-shield-halved',
            },
            {
                label: 'ICD-10',
                labelEn: 'ICD-10',
                href: '/datamaster/medis/icd10',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-book-medical',
            },
            {
                label: 'ICD-9',
                labelEn: 'ICD-9',
                href: '/datamaster/medis/icd9',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-book-medical',
            },
            {
                label: 'Jenis Diet',
                labelEn: 'Diet Type',
                href: '/datamaster/medis/jenis-diet',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-utensils',
            },
            {
                label: 'Makanan',
                labelEn: 'Food',
                href: '/datamaster/medis/makanan',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-apple-whole',
            },
            {
                label: 'Sarana',
                labelEn: 'Facility',
                href: '/datamaster/medis/sarana',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-location-dot',
            },
            {
                label: 'Spesialis',
                labelEn: 'Specialist',
                href: '/datamaster/medis/spesialis',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-user-doctor',
            },
            {
                label: 'Subspesialis Mapping',
                labelEn: 'Subspecialist Mapping',
                href: '/datamaster/medis/subspesialis-mapping',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-people-arrows',
            },
            {
                label: 'Radiologi Jenis',
                labelEn: 'Radiology Type',
                href: '/datamaster/medis/radiologi-jenis',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-x-ray',
            },
            {
                label: 'Pemeriksaan Radiologi',
                labelEn: 'Radiology Examination',
                href: '/datamaster/medis/radiologi-pemeriksaan',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-radiation',
            },
            {
                label: 'HTT Pemeriksaan',
                labelEn: 'HTT Examination',
                href: '/datamaster/medis/htt-pemeriksaan',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-clipboard-check',
            },
            {
                label: 'Subpemeriksaan HTT',
                labelEn: 'HTT Sub-examination',
                href: '/datamaster/medis/htt-subpemeriksaan',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-clipboard-list',
            },
            {
                label: 'Penggunaan Obat',
                labelEn: 'Medication Use',
                href: '/datamaster/medis/penggunaan-obat',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-pills',
            },
            {
                label: 'Kategori Tindakan',
                labelEn: 'Action Category',
                href: '/datamaster/medis/kategori-tindakan',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-layer-group',
            },
            {
                label: 'Perawatan dan Tindakan',
                labelEn: 'Treatments and Actions',
                href: '/datamaster/medis/tindakan',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-stethoscope',
            },
            {
                label: 'Group Lab',
                labelEn: 'Lab Group',
                href: '/datamaster/medis/group-lab',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-flask',
            },
        ],
    },
    {
        kunci: 'dm-gudang',
        judul: 'Gudang',
        judulEn: 'Warehouse',
        items: [
            {
                label: 'Satuan Barang',
                labelEn: 'Unit of Measure',
                href: '/datamaster/gudang/satuan-barang',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-tag',
            },
            {
                label: 'Kategori Barang',
                labelEn: 'Item Category',
                href: '/datamaster/gudang/kategori-barang',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-tags',
            },
            {
                label: 'Supplier',
                labelEn: 'Supplier',
                href: '/datamaster/gudang/supplier',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-truck',
            },
            {
                label: 'Daftar Harga Jual',
                labelEn: 'Selling Price List',
                href: '/datamaster/gudang/daftar-harga-jual',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-dollar-sign',
            },
            {
                label: 'Daftar Harga Jual Klinik',
                labelEn: 'Clinic Selling Price List',
                href: '/datamaster/gudang/daftar-harga-jual-klinik',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-hospital',
            },
            {
                label: 'Daftar Barang',
                labelEn: 'Item List',
                href: '/datamaster/gudang/daftar-barang',
                izin: 'master_data.view',
                ikon: 'fa-solid fa-boxes-stacked',
            },
        ],
    },
    {
        kunci: 'dm-aplikasi',
        judul: 'Aplikasi',
        judulEn: 'Application',
        items: [
            {
                label: 'Pengaturan Aplikasi',
                labelEn: 'Application Settings',
                href: '/pengaturan',
                izin: 'settings.view',
                ikon: 'fa-solid fa-gear',
            },
        ],
    },
];

const SEMUA_ITEM_NAV: NavItem[] = [
    ...NAV,
    ...GRUP_PELAYANAN,
    ...GRUP_KASIR,
    ...GRUP_APOTEK,
    ...GRUP_PENUNJANG,
    ...GRUP_SDM,
    ...GRUP_RAWAT_INAP,
    ...GRUP_GUDANG,
    ...GRUP_LAYANAN_KHUSUS,
    ...GRUP_DATA_MASTER.flatMap((g) => g.items),
];

function Ikon({ kelas }: { kelas: string }) {
    return (
        <i
            className={`${kelas} w-[18px] shrink-0 text-center text-sm transition-transform duration-200 group-hover/nav:scale-125`}
            aria-hidden="true"
        />
    );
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

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const { auth, fasilitas, tampilan, web_setting, sidebarOpen } = page.props;
    const [terbuka, setTerbuka] = useState(sidebarOpen ?? true);
    const [menuTerbuka, setMenuTerbuka] = useState(false);
    const [kueri, setKueri] = useState('');
    const [indeksAktif, setIndeksAktif] = useState(0);
    const keluar = useForm({});
    const [profilTerbuka, setProfilTerbuka] = useState(false);
    const [notifTerbuka, setNotifTerbuka] = useState(false);
    const [paletTerbuka, setPaletTerbuka] = useState(false);
    const [gelap, setGelap] = useState(false);
    const [modeTema, setModeTema] = useState<'terang' | 'gelap' | 'sistem'>(tampilan.tema);
    const [aksen, setAksen] = useState(tampilan.aksen);
    const [kepadatan, setKepadatan] = useState<'ringkas' | 'nyaman' | 'luas'>(tampilan.kepadatan);
    const [kontainer, setKontainer] = useState<'penuh' | 'terbatas'>(tampilan.kontainer);
    const [tataLetak, setTataLetak] = useState<'sidebar' | 'mini' | 'compact' | 'floating' | 'topnav' | 'hybrid'>(
        tampilan.tataLetak,
    );
    const [grupTutup, setGrupTutup] = useState<ReadonlySet<string>>(
        () => new Set(tampilan.grup ? tampilan.grup.split('-').filter(Boolean) : []),
    );
    const [bahasaUi, setBahasaUi] = useState<Bahasa>(tampilan.bahasa);
    const bahasa = bahasaUi;
    const s = kamus[bahasa];
    const labelItem = (item: NavItem) => (bahasa === 'en' ? item.labelEn : item.label);
    const profilRef = useRef<HTMLDivElement>(null);

    // Preferensi permanen di cookie (1 tahun) agar terbaca server render pertama;
    // localStorage tetap ditulis sebagai lapis cat awal sebelum render.
    const simpanPreferensi = (nama: string, nilai: string) => {
        document.cookie = `${nama}=${nilai}; path=/; max-age=31536000; SameSite=Lax`;
        try {
            localStorage.setItem(nama, nilai);
        } catch {
            // Penyimpanan lokal tidak tersedia.
        }
    };

    useEffect(() => {
        setGelap(document.documentElement.classList.contains('dark'));
    }, []);

    useEffect(() => {
        if (modeTema !== 'sistem') return;
        const media = window.matchMedia('(prefers-color-scheme: dark)');
        const terapkan = () => {
            setGelap(media.matches);
            document.documentElement.classList.toggle('dark', media.matches);
        };
        terapkan();
        media.addEventListener('change', terapkan);
        return () => media.removeEventListener('change', terapkan);
    }, [modeTema]);

    useEffect(() => {
        if (!profilTerbuka && !notifTerbuka && !paletTerbuka) return;
        const tutup = (e: MouseEvent) => {
            if (profilRef.current && !profilRef.current.contains(e.target as Node)) {
                setProfilTerbuka(false);
                setNotifTerbuka(false);
                setPaletTerbuka(false);
            }
        };
        document.addEventListener('mousedown', tutup);
        return () => document.removeEventListener('mousedown', tutup);
    }, [profilTerbuka, notifTerbuka, paletTerbuka]);

    const terapkanGelap = (nilai: boolean) => {
        setGelap(nilai);
        document.documentElement.classList.toggle('dark', nilai);
    };

    const pilihMode = (mode: 'terang' | 'gelap' | 'sistem') => {
        setModeTema(mode);
        terapkanGelap(
            mode === 'gelap'
                ? true
                : mode === 'sistem'
                  ? window.matchMedia('(prefers-color-scheme: dark)').matches
                  : false,
        );
        simpanPreferensi('tema', mode);
    };

    const alihGelap = () => pilihMode(gelap ? 'terang' : 'gelap');

    const pilihAksen = (nilai: string) => {
        setAksen(nilai);
        document.documentElement.dataset.accent = nilai;
        simpanPreferensi('aksen', nilai);
    };

    const pilihKepadatan = (nilai: 'ringkas' | 'nyaman' | 'luas') => {
        setKepadatan(nilai);
        document.documentElement.dataset.density = nilai;
        simpanPreferensi('kepadatan', nilai);
    };

    const pilihKontainer = (nilai: 'penuh' | 'terbatas') => {
        setKontainer(nilai);
        simpanPreferensi('kontainer', nilai);
    };

    const pilihBahasa = (nilai: Bahasa) => {
        setBahasaUi(nilai);
        document.documentElement.lang = nilai;
        simpanPreferensi('bahasa', nilai);
    };

    const kelasOpsi = (aktif: boolean) =>
        `flex cursor-pointer flex-col items-center justify-center gap-1.5 rounded-lg border px-2 py-2.5 text-xs ${
            aktif
                ? 'border-teal-600 bg-teal-50 font-medium text-teal-800 dark:border-teal-400 dark:bg-teal-900/30 dark:text-teal-200'
                : 'border-stone-200 text-stone-600 hover:bg-stone-50 dark:border-stone-700 dark:text-stone-300 dark:hover:bg-stone-800'
        }`;

    const boleh = (izin: string) => izin === '' || auth.permissions.includes(izin);
    const saring = (items: NavItem[]) => items.filter((i) => boleh(i.izin));

    const semuaMenu = SEMUA_ITEM_NAV.filter((i) => boleh(i.izin));
    const hasilCari = semuaMenu.filter((i) => labelItem(i).toLowerCase().includes(kueri.trim().toLowerCase()));

    const [pintasanTerbuka, setPintasanTerbuka] = useState(false);

    useEffect(() => {
        const pintas = (e: KeyboardEvent) => {
            if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
                e.preventDefault();
                setMenuTerbuka((lama) => !lama);
                setKueri('');
                setIndeksAktif(0);
                return;
            }
            if (e.key === 'Escape') {
                setProfilTerbuka(false);
                setNotifTerbuka(false);
                setPaletTerbuka(false);
                setPintasanTerbuka(false);
                return;
            }
            if (e.key === '?') {
                const target = e.target as HTMLElement | null;
                if (target?.closest('input, textarea, select, [contenteditable]')) return;
                e.preventDefault();
                setPintasanTerbuka((lama) => !lama);
            }
        };
        window.addEventListener('keydown', pintas);
        return () => window.removeEventListener('keydown', pintas);
    }, []);

    const bukaMenu = () => {
        setKueri('');
        setIndeksAktif(0);
        setMenuTerbuka(true);
    };

    const tutupMenu = () => setMenuTerbuka(false);

    const pilihMenu = (item: NavItem) => {
        tutupMenu();
        router.visit(item.href);
    };

    const pilihTataLetak = (mode: 'sidebar' | 'mini' | 'compact' | 'floating' | 'topnav' | 'hybrid') => {
        setTataLetak(mode);
        const baruTerbuka = !(mode === 'mini' || mode === 'hybrid' || mode === 'topnav');
        setTerbuka(baruTerbuka);
        document.cookie = `sidebar_state=${baruTerbuka}; path=/; max-age=31536000; SameSite=Lax`;
        simpanPreferensi('tataLetak', mode);
    };

    // Toggle ‹/› hanya membuka/menutup sidebar; pilihan tata letak tidak ditimpa,
    // jadi mode yang dipilih (mis. Floating) kembali persis seperti semula.
    const alihSidebar = () => {
        const baru = !terbuka;
        setTerbuka(baru);
        document.cookie = `sidebar_state=${baru}; path=/; max-age=31536000; SameSite=Lax`;
    };

    const alihGrup = (kunci: string) => {
        setGrupTutup((lama) => {
            const baru = new Set(lama);
            if (baru.has(kunci)) baru.delete(kunci);
            else baru.add(kunci);
            document.cookie = `grup=${[...baru].join('-')}; path=/; max-age=31536000; SameSite=Lax`;
            return baru;
        });
    };

    const tautanNav = (item: NavItem, miring = false) => {
        const aktif = page.url === item.href || page.url.startsWith(`${item.href}?`);
        return (
            <Link
                key={item.href}
                href={item.href}
                title={labelItem(item)}
                aria-label={labelItem(item)}
                className={`group/nav flex items-center rounded-lg text-sm ${
                    terbuka
                        ? tataLetak === 'compact'
                            ? 'gap-2 px-2 py-1.5 text-[13px]'
                            : miring
                              ? 'gap-3 py-2 pr-3 pl-6'
                              : 'gap-3 px-3 py-2'
                        : 'justify-center px-0 py-2.5'
                } ${
                    aktif
                        ? 'bg-gradient-to-r from-teal-600 to-cyan-600 font-semibold text-white shadow-md shadow-teal-600/40'
                        : 'text-stone-900 hover:bg-stone-100 hover:text-black dark:text-stone-100 dark:hover:bg-stone-800 dark:hover:text-white'
                }`}
            >
                <Ikon kelas={item.ikon} />
                {terbuka ? labelItem(item) : null}
            </Link>
        );
    };

    const grup = (kunci: string, judul: string, items: NavItem[]) => {
        const tampil = saring(items);
        if (tampil.length === 0) return null;
        const tertutup = grupTutup.has(kunci);
        return (
            <div key={kunci}>
                {terbuka ? (
                    <button
                        type="button"
                        onClick={() => alihGrup(kunci)}
                        aria-expanded={!tertutup}
                        className="flex w-full cursor-pointer items-center justify-between rounded-md px-3 pt-4 pb-1 text-left text-[11px] font-semibold tracking-wider text-stone-900 uppercase hover:text-black dark:text-stone-100 dark:hover:text-white"
                    >
                        {judul}
                        <i className="fa-solid fa-chevron-down" aria-hidden="true" />
                    </button>
                ) : null}
                {tertutup && terbuka ? null : (
                    <div className="space-y-0.5">{tampil.map((item) => tautanNav(item))}</div>
                )}
            </div>
        );
    };

    const grupDataMaster = () => {
        const adaItem = GRUP_DATA_MASTER.some((g) => saring(g.items).length > 0);
        if (!adaItem) return null;

        if (!terbuka) {
            return (
                <div className="space-y-0.5">
                    {GRUP_DATA_MASTER.flatMap((g) => saring(g.items)).map((item) => tautanNav(item))}
                </div>
            );
        }

        const dmTertutup = grupTutup.has('datamaster');
        const kelasJudul =
            'flex w-full cursor-pointer items-center justify-between rounded-md px-3 pt-4 pb-1 text-left text-[11px] font-semibold tracking-wider text-stone-900 uppercase hover:text-black dark:text-stone-100 dark:hover:text-white';
        const kelasSubJudul =
            'flex w-full cursor-pointer items-center justify-between rounded-md px-3 pt-2.5 pb-1 text-left text-xs font-semibold text-stone-900 hover:text-black dark:text-stone-100 dark:hover:text-white';
        const chevron = (tertutup: boolean) => (
            <i
                className={`fa-solid fa-chevron-down transition-transform duration-200 ${tertutup ? '-rotate-90' : ''}`}
                aria-hidden="true"
            />
        );

        return (
            <div>
                <button
                    type="button"
                    onClick={() => alihGrup('datamaster')}
                    aria-expanded={!dmTertutup}
                    className={kelasJudul}
                >
                    {s.grupDataMaster}
                    {chevron(dmTertutup)}
                </button>
                {!dmTertutup
                    ? GRUP_DATA_MASTER.map((sub) => {
                          const tampil = saring(sub.items);
                          if (tampil.length === 0) return null;
                          const subTertutup = grupTutup.has(sub.kunci);
                          return (
                              <div key={sub.kunci}>
                                  <button
                                      type="button"
                                      onClick={() => alihGrup(sub.kunci)}
                                      aria-expanded={!subTertutup}
                                      className={kelasSubJudul}
                                  >
                                      {bahasa === 'en' ? sub.judulEn : sub.judul}
                                      {chevron(subTertutup)}
                                  </button>
                                  {!subTertutup ? (
                                      <div className="space-y-0.5">{tampil.map((item) => tautanNav(item, true))}</div>
                                  ) : null}
                              </div>
                          );
                      })
                    : null}
            </div>
        );
    };

    return (
        <div className="relative flex min-h-screen bg-stone-50 text-stone-900 dark:bg-stone-950 dark:text-stone-100">
            {tataLetak !== 'topnav' ? (
                <aside
                    className={
                        tataLetak === 'floating'
                            ? `sticky top-3 mx-3 flex h-[calc(100vh-24px)] shrink-0 flex-col rounded-2xl border border-stone-200 bg-white shadow-lg transition-all duration-300 dark:border-stone-800 dark:bg-stone-900 ${
                                  terbuka ? 'w-60 sm:w-64' : 'w-[68px]'
                              }`
                            : `sticky top-0 flex h-screen shrink-0 flex-col border-r border-stone-200 bg-white transition-all duration-300 dark:border-stone-800 dark:bg-stone-900 ${
                                  !terbuka ? 'w-[68px]' : tataLetak === 'compact' ? 'w-52' : 'w-60 sm:w-64'
                              }`
                    }
                >
                    <div
                        className={`flex h-[63px] items-center border-b border-stone-100 ${
                            terbuka ? 'gap-3 px-5' : 'justify-center px-2'
                        }`}
                    >
                        <img src={logo} alt="" className="size-10 shrink-0 rounded-lg object-contain" />
                        {terbuka ? (
                            <div className="min-w-0">
                                <p className="truncate text-sm font-bold">{web_setting?.nama ?? 'Medisarva'}</p>
                                <p className="text-[10px] font-medium tracking-[0.22em] text-stone-400 uppercase">
                                    {fasilitas ? `${fasilitas.jenis_label}` : 'Dashboard'}
                                </p>
                            </div>
                        ) : null}
                    </div>
                    <nav className="flex-1 overflow-y-auto px-3 py-2">
                        {grup('navigasi', s.grupUmum, NAV)}
                        {grup('layanan', s.grupPelayanan, GRUP_PELAYANAN)}
                        {grup('kasir', s.grupKasir, GRUP_KASIR)}
                        {grup('apotek', s.grupApotek, GRUP_APOTEK)}
                        {grup('penunjang', s.grupPenunjang, GRUP_PENUNJANG)}
                        {grup('sdm', s.grupSdm, GRUP_SDM)}
                        {grup('rawat-inap', s.grupRawatInap, GRUP_RAWAT_INAP)}
                        {grup('gudang', s.grupGudang, GRUP_GUDANG)}
                        {grup('layanan-khusus', s.grupLayananKhusus, GRUP_LAYANAN_KHUSUS)}
                        {grupDataMaster()}
                    </nav>
                    <div
                        className={`border-t border-stone-100 py-4 ${
                            terbuka ? 'flex items-center gap-3 px-5' : 'flex flex-col items-center gap-2 px-2'
                        }`}
                    >
                        <Link
                            href="/profil"
                            title={s.profil}
                            aria-label={s.klikProfil}
                            className={
                                terbuka ? 'flex min-w-0 flex-1 items-center gap-3 rounded-lg' : 'flex rounded-lg'
                            }
                        >
                            <span className="flex size-9 shrink-0 items-center justify-center rounded-full bg-teal-700 text-xs font-bold text-white">
                                {inisial(auth.user?.name ?? 'P')}
                            </span>
                            {terbuka ? (
                                <div className="min-w-0 flex-1">
                                    <p className="truncate text-sm font-medium">{auth.user?.name ?? s.pengguna}</p>
                                    <p className="truncate text-xs text-stone-500">
                                        {auth.user?.roles[0] ?? auth.user?.email}
                                    </p>
                                </div>
                            ) : null}
                        </Link>
                        {terbuka ? (
                            <button
                                type="button"
                                onClick={() => keluar.post('/logout')}
                                disabled={keluar.processing}
                                aria-label={s.keluar}
                                title={s.keluar}
                                className="shrink-0 rounded-md p-2 text-stone-400 hover:bg-stone-50 hover:text-stone-700"
                            >
                                <i className="fa-solid fa-right-from-bracket text-base" aria-hidden="true" />
                            </button>
                        ) : null}
                    </div>
                </aside>
            ) : null}

            {tataLetak !== 'topnav' ? (
                <button
                    type="button"
                    onClick={alihSidebar}
                    aria-expanded={terbuka}
                    aria-label={terbuka ? s.sembunyikanMenu : s.tampilkanMenu}
                    title={terbuka ? s.sembunyikanMenu : s.tampilkanMenu}
                    className={`absolute top-[72px] z-30 flex size-6 -translate-x-1/2 cursor-pointer items-center justify-center rounded-full border border-stone-200 bg-white text-stone-500 shadow-sm transition-all duration-300 hover:text-teal-700 ${
                        !terbuka
                            ? tataLetak === 'floating'
                                ? 'left-[80px]'
                                : 'left-[68px]'
                            : tataLetak === 'floating'
                              ? 'left-[252px] sm:left-[268px]'
                              : tataLetak === 'compact'
                                ? 'left-[208px]'
                                : 'left-[240px] sm:left-[256px]'
                    }`}
                >
                    <i className="fa-solid fa-chevron-left text-sm" aria-hidden="true" />
                </button>
            ) : null}

            <div className="min-w-0 flex-1">
                <header className="sticky top-0 z-10 flex h-[63px] items-center gap-3 border-b border-stone-200 bg-white px-4 sm:px-6 dark:border-stone-800 dark:bg-stone-900">
                    <button
                        type="button"
                        onClick={bukaMenu}
                        aria-label={s.cariMenu}
                        className="relative hidden w-full max-w-md cursor-text items-center rounded-lg border border-stone-200 bg-stone-50 py-2 pr-3 pl-9 text-left text-sm text-stone-400 outline-none hover:border-stone-300 sm:block dark:border-stone-700 dark:bg-stone-800 dark:hover:border-stone-600"
                    >
                        <i
                            className="fa-solid fa-magnifying-glass pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-stone-400 text-base"
                            aria-hidden="true"
                        />
                        {s.pencarianPlaceholder}
                        <kbd className="absolute top-1/2 right-2.5 -translate-y-1/2 rounded border border-stone-300 bg-white px-1.5 text-[10px] font-medium text-stone-400 dark:border-stone-600 dark:bg-stone-900">
                            Ctrl K
                        </kbd>
                    </button>
                    <div className="relative ml-auto flex items-center gap-1.5" ref={profilRef}>
                        <button
                            type="button"
                            onClick={() => setPintasanTerbuka(true)}
                            aria-label={s.pintasan}
                            title={s.pintasan}
                            className="cursor-pointer rounded-full p-2 text-stone-500 transition-transform duration-200 hover:scale-110 hover:bg-stone-50 hover:text-stone-800 dark:text-stone-300 dark:hover:bg-stone-800"
                        >
                            <i className="fa-solid fa-keyboard text-base" aria-hidden="true" />
                        </button>
                        <button
                            type="button"
                            onClick={alihGelap}
                            aria-label={gelap ? s.modeTerang : s.modeGelap}
                            title={gelap ? s.modeTerang : s.modeGelap}
                            className="cursor-pointer rounded-full p-2 text-stone-500 transition-transform duration-200 hover:scale-110 hover:bg-stone-50 hover:text-stone-800 dark:text-stone-300 dark:hover:bg-stone-800"
                        >
                            {gelap ? (
                                <i className="fa-solid fa-sun text-base" aria-hidden="true" />
                            ) : (
                                <i className="fa-solid fa-moon text-base" aria-hidden="true" />
                            )}
                        </button>
                        <div className="relative">
                            <button
                                type="button"
                                onClick={() => {
                                    setPaletTerbuka((lama) => !lama);
                                    setNotifTerbuka(false);
                                    setProfilTerbuka(false);
                                }}
                                aria-expanded={paletTerbuka}
                                aria-label={s.warnaTema}
                                title={s.warnaTema}
                                className="cursor-pointer rounded-full p-2 text-stone-500 transition-transform duration-200 hover:scale-110 hover:bg-stone-50 hover:text-stone-800 dark:text-stone-300 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-palette text-base" aria-hidden="true" />
                            </button>
                            {paletTerbuka ? (
                                <div className="absolute top-full right-0 z-40 mt-2 max-h-[85vh] w-[340px] max-w-[calc(100vw-2rem)] overflow-y-auto rounded-xl border border-stone-200 bg-white p-4 shadow-xl dark:border-stone-800 dark:bg-stone-900">
                                    <div className="flex items-start justify-between gap-3">
                                        <div>
                                            <h3 className="text-sm font-semibold">{s.sesuaikan}</h3>
                                            <p className="mt-0.5 text-xs text-stone-500">{s.sesuaikanSub}</p>
                                        </div>
                                        <button
                                            type="button"
                                            onClick={() => setPaletTerbuka(false)}
                                            aria-label={s.tutup}
                                            className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                                        >
                                            <i className="fa-solid fa-xmark text-base" aria-hidden="true" />
                                        </button>
                                    </div>

                                    <h4 className="mt-4 text-sm font-semibold">{s.tema}</h4>
                                    <div className="mt-2 grid grid-cols-3 gap-2">
                                        {(
                                            [
                                                { id: 'terang', label: s.terang, ikon: 'fa-solid fa-gear' },
                                                { id: 'gelap', label: s.gelap, ikon: 'fa-solid fa-gear' },
                                                { id: 'sistem', label: s.sistem, ikon: 'fa-solid fa-gear' },
                                            ] as const
                                        ).map((pilihan) => (
                                            <button
                                                key={pilihan.id}
                                                type="button"
                                                onClick={() => pilihMode(pilihan.id)}
                                                aria-pressed={modeTema === pilihan.id}
                                                className={kelasOpsi(modeTema === pilihan.id)}
                                            >
                                                <i className={`${pilihan.ikon} text-xl`} aria-hidden="true" />
                                                {pilihan.label}
                                            </button>
                                        ))}
                                    </div>

                                    <h4 className="mt-5 text-sm font-semibold">{s.bahasa}</h4>
                                    <div className="mt-2 grid grid-cols-2 gap-2">
                                        {(
                                            [
                                                { id: 'id', label: 'Indonesia' },
                                                { id: 'en', label: 'English' },
                                            ] as { id: Bahasa; label: string }[]
                                        ).map((pilihan) => (
                                            <button
                                                key={pilihan.id}
                                                type="button"
                                                onClick={() => pilihBahasa(pilihan.id)}
                                                aria-pressed={bahasa === pilihan.id}
                                                className={kelasOpsi(bahasa === pilihan.id)}
                                            >
                                                {pilihan.label}
                                            </button>
                                        ))}
                                    </div>

                                    <h4 className="mt-5 text-sm font-semibold">{s.warna}</h4>
                                    <div className="mt-2 grid grid-cols-3 gap-2">
                                        {[
                                            { id: 'emerald', label: s.warnaEmerald, warna: '#059669' },
                                            { id: 'biru', label: s.warnaBiru, warna: '#2563eb' },
                                            { id: 'ungu', label: s.warnaUngu, warna: '#7c3aed' },
                                            { id: 'rose', label: s.warnaRose, warna: '#e11d48' },
                                            { id: 'oranye', label: s.warnaOranye, warna: '#ea580c' },
                                            { id: 'slate', label: s.warnaSlate, warna: '#64748b' },
                                        ].map((pilihan) => (
                                            <button
                                                key={pilihan.id}
                                                type="button"
                                                onClick={() => pilihAksen(pilihan.id)}
                                                aria-pressed={aksen === pilihan.id}
                                                className={kelasOpsi(aksen === pilihan.id)}
                                            >
                                                <span
                                                    className="size-5 rounded-full"
                                                    style={{ backgroundColor: pilihan.warna }}
                                                />
                                                {pilihan.label}
                                            </button>
                                        ))}
                                    </div>

                                    <h4 className="mt-5 text-sm font-semibold">{s.kepadatan}</h4>
                                    <div className="mt-2 grid grid-cols-3 gap-2">
                                        {(
                                            [
                                                { id: 'ringkas', label: s.ringkas, ikon: 'fa-solid fa-gear' },
                                                { id: 'nyaman', label: s.nyaman, ikon: 'fa-solid fa-gear' },
                                                { id: 'luas', label: s.luas, ikon: 'fa-solid fa-gear' },
                                            ] as const
                                        ).map((pilihan) => (
                                            <button
                                                key={pilihan.id}
                                                type="button"
                                                onClick={() => pilihKepadatan(pilihan.id)}
                                                aria-pressed={kepadatan === pilihan.id}
                                                className={kelasOpsi(kepadatan === pilihan.id)}
                                            >
                                                <i className={`${pilihan.ikon} text-xl`} aria-hidden="true" />
                                                {pilihan.label}
                                            </button>
                                        ))}
                                    </div>

                                    <h4 className="mt-5 text-sm font-semibold">{s.tataLetak}</h4>
                                    <div className="mt-2 grid grid-cols-2 gap-2">
                                        {(
                                            [
                                                {
                                                    id: 'sidebar',
                                                    label: s.layoutSidebar,
                                                    pratinjau: (
                                                        <>
                                                            <span className="flex w-8 flex-col gap-1 border-r border-stone-200 bg-white p-1.5 dark:border-stone-700 dark:bg-stone-900">
                                                                <span className="h-1 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="h-1 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="h-1 rounded bg-stone-300 dark:bg-stone-600" />
                                                            </span>
                                                            <span className="flex-1 space-y-1.5 p-1.5">
                                                                <span className="block h-1.5 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="block h-1.5 w-2/3 rounded bg-stone-300 dark:bg-stone-600" />
                                                            </span>
                                                        </>
                                                    ),
                                                },
                                                {
                                                    id: 'mini',
                                                    label: s.layoutMini,
                                                    pratinjau: (
                                                        <>
                                                            <span className="flex w-3.5 flex-col items-center gap-1 border-r border-stone-200 bg-white p-1 dark:border-stone-700 dark:bg-stone-900">
                                                                <span className="size-1 rounded-full bg-stone-400" />
                                                                <span className="size-1 rounded-full bg-stone-400" />
                                                                <span className="size-1 rounded-full bg-stone-400" />
                                                            </span>
                                                            <span className="flex-1 space-y-1.5 p-1.5">
                                                                <span className="block h-1.5 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="block h-1.5 w-2/3 rounded bg-stone-300 dark:bg-stone-600" />
                                                            </span>
                                                        </>
                                                    ),
                                                },
                                                {
                                                    id: 'compact',
                                                    label: s.layoutCompact,
                                                    pratinjau: (
                                                        <>
                                                            <span className="flex w-6 flex-col gap-0.5 border-r border-stone-200 bg-white p-1 dark:border-stone-700 dark:bg-stone-900">
                                                                <span className="h-0.5 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="h-0.5 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="h-0.5 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="h-0.5 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="h-0.5 rounded bg-stone-300 dark:bg-stone-600" />
                                                            </span>
                                                            <span className="flex-1 space-y-1.5 p-1.5">
                                                                <span className="block h-1.5 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="block h-1.5 w-2/3 rounded bg-stone-300 dark:bg-stone-600" />
                                                            </span>
                                                        </>
                                                    ),
                                                },
                                                {
                                                    id: 'floating',
                                                    label: s.layoutFloating,
                                                    pratinjau: (
                                                        <>
                                                            <span className="m-1.5 flex w-6 flex-col gap-1 rounded-md border border-stone-300 bg-white p-1 shadow-sm dark:border-stone-600 dark:bg-stone-900">
                                                                <span className="h-1 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="h-1 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="h-1 rounded bg-stone-300 dark:bg-stone-600" />
                                                            </span>
                                                            <span className="flex-1 space-y-1.5 p-1.5 pl-0">
                                                                <span className="block h-1.5 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="block h-1.5 w-2/3 rounded bg-stone-300 dark:bg-stone-600" />
                                                            </span>
                                                        </>
                                                    ),
                                                },
                                                {
                                                    id: 'topnav',
                                                    label: s.layoutTopnav,
                                                    pratinjau: (
                                                        <span className="flex w-full flex-col">
                                                            <span className="flex h-3 items-center gap-1 border-b border-stone-200 bg-white px-1.5 dark:border-stone-700 dark:bg-stone-900">
                                                                <span className="size-1 rounded-full bg-stone-400" />
                                                                <span className="size-1 rounded-full bg-stone-400" />
                                                                <span className="size-1 rounded-full bg-stone-400" />
                                                            </span>
                                                            <span className="flex-1 space-y-1.5 p-1.5">
                                                                <span className="block h-1.5 rounded bg-stone-300 dark:bg-stone-600" />
                                                                <span className="block h-1.5 w-2/3 rounded bg-stone-300 dark:bg-stone-600" />
                                                            </span>
                                                        </span>
                                                    ),
                                                },
                                                {
                                                    id: 'hybrid',
                                                    label: s.layoutHybrid,
                                                    pratinjau: (
                                                        <span className="flex w-full flex-col">
                                                            <span className="flex h-3 items-center gap-1 border-b border-stone-200 bg-white px-1.5 dark:border-stone-700 dark:bg-stone-900">
                                                                <span className="size-1 rounded-full bg-stone-400" />
                                                                <span className="size-1 rounded-full bg-stone-400" />
                                                            </span>
                                                            <span className="flex flex-1">
                                                                <span className="flex w-3.5 flex-col items-center gap-1 border-r border-stone-200 bg-white p-1 dark:border-stone-700 dark:bg-stone-900">
                                                                    <span className="size-1 rounded-full bg-stone-400" />
                                                                    <span className="size-1 rounded-full bg-stone-400" />
                                                                </span>
                                                                <span className="flex-1 space-y-1.5 p-1.5">
                                                                    <span className="block h-1.5 rounded bg-stone-300 dark:bg-stone-600" />
                                                                    <span className="block h-1.5 w-2/3 rounded bg-stone-300 dark:bg-stone-600" />
                                                                </span>
                                                            </span>
                                                        </span>
                                                    ),
                                                },
                                            ] as const
                                        ).map((pilihan) => (
                                            <button
                                                key={pilihan.id}
                                                type="button"
                                                onClick={() => pilihTataLetak(pilihan.id)}
                                                aria-pressed={tataLetak === pilihan.id}
                                                className={`${kelasOpsi(tataLetak === pilihan.id)} gap-2`}
                                            >
                                                <span className="flex h-12 w-full overflow-hidden rounded-md border border-stone-200 bg-stone-50 dark:border-stone-700 dark:bg-stone-800">
                                                    {pilihan.pratinjau}
                                                </span>
                                                {pilihan.label}
                                            </button>
                                        ))}
                                    </div>

                                    <h4 className="mt-5 text-sm font-semibold">{s.lebarKonten}</h4>
                                    <div className="mt-2 grid grid-cols-2 gap-2">
                                        {(
                                            [
                                                { id: 'penuh', label: s.kontenPenuh, ikon: 'fa-solid fa-gear' },
                                                {
                                                    id: 'terbatas',
                                                    label: s.kontenTerbatas,
                                                    ikon: 'fa-solid fa-gear',
                                                },
                                            ] as const
                                        ).map((pilihan) => (
                                            <button
                                                key={pilihan.id}
                                                type="button"
                                                onClick={() => pilihKontainer(pilihan.id)}
                                                aria-pressed={kontainer === pilihan.id}
                                                className={kelasOpsi(kontainer === pilihan.id)}
                                            >
                                                <i className={`${pilihan.ikon} text-xl`} aria-hidden="true" />
                                                {pilihan.label}
                                            </button>
                                        ))}
                                    </div>
                                </div>
                            ) : null}
                        </div>
                        <div className="relative">
                            <button
                                type="button"
                                onClick={() => {
                                    setNotifTerbuka((lama) => !lama);
                                    setPaletTerbuka(false);
                                    setProfilTerbuka(false);
                                }}
                                aria-expanded={notifTerbuka}
                                aria-label={s.notifikasi}
                                title={s.notifikasi}
                                className="relative cursor-pointer rounded-full p-2 text-stone-500 transition-transform duration-200 hover:scale-110 hover:bg-stone-50 hover:text-stone-800 dark:text-stone-300 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-bell text-base" aria-hidden="true" />
                            </button>
                            {notifTerbuka ? (
                                <div className="absolute top-full right-0 z-40 mt-2 w-80 max-w-[calc(100vw-2rem)] overflow-hidden rounded-xl border border-stone-200 bg-white shadow-xl dark:border-stone-800 dark:bg-stone-900">
                                    <div className="flex items-center justify-between border-b border-stone-100 px-4 py-3 dark:border-stone-800">
                                        <p className="text-sm font-semibold">{s.notifikasi}</p>
                                    </div>
                                    <div className="px-4 py-10 text-center">
                                        <i
                                            className="fa-solid fa-bell mx-auto text-stone-300 dark:text-stone-600 text-4xl"
                                            aria-hidden="true"
                                        />
                                        <p className="mt-3 text-sm font-medium">{s.belumAdaNotifikasi}</p>
                                        <p className="mt-1 text-xs text-stone-500">{s.notifBaruMuncul}</p>
                                    </div>
                                    <Link
                                        href="/notifikasi"
                                        onClick={() => setNotifTerbuka(false)}
                                        className="block border-t border-stone-100 px-4 py-3 text-center text-sm font-medium text-teal-700 hover:underline dark:border-stone-800 dark:text-teal-300"
                                    >
                                        {s.lihatSemuaNotifikasi}
                                    </Link>
                                </div>
                            ) : null}
                        </div>
                        <div className="relative">
                            <button
                                type="button"
                                onClick={() => {
                                    setProfilTerbuka((lama) => !lama);
                                    setNotifTerbuka(false);
                                    setPaletTerbuka(false);
                                }}
                                aria-expanded={profilTerbuka}
                                aria-haspopup="menu"
                                aria-label={s.menuProfil}
                                title={s.profil}
                                className="flex size-9 cursor-pointer items-center justify-center rounded-full bg-teal-700 text-xs font-bold text-white hover:bg-teal-800"
                            >
                                {inisial(auth.user?.name ?? 'P')}
                            </button>
                            {profilTerbuka ? (
                                <div
                                    role="menu"
                                    className="absolute top-full right-0 z-40 mt-2 w-64 overflow-hidden rounded-xl border border-stone-200 bg-white shadow-xl dark:border-stone-800 dark:bg-stone-900"
                                >
                                    <Link
                                        href="/profil"
                                        onClick={() => setProfilTerbuka(false)}
                                        className="block px-4 py-3 hover:bg-stone-50 dark:hover:bg-stone-800"
                                    >
                                        <p className="truncate text-sm font-semibold">
                                            {auth.user?.name ?? s.pengguna}
                                        </p>
                                        <p className="truncate text-xs text-stone-500">{auth.user?.email}</p>
                                    </Link>
                                    <div className="border-t border-stone-100 py-1.5">
                                        <Link
                                            href="/pengaturan-akun"
                                            role="menuitem"
                                            onClick={() => setProfilTerbuka(false)}
                                            className="flex items-center gap-3 px-4 py-2 text-sm text-stone-700 hover:bg-stone-50"
                                        >
                                            <Ikon kelas="fa-solid fa-gear" />
                                            {s.pengaturan}
                                        </Link>
                                        <Link
                                            href="/notifikasi"
                                            role="menuitem"
                                            onClick={() => setProfilTerbuka(false)}
                                            className="flex items-center gap-3 px-4 py-2 text-sm text-stone-700 hover:bg-stone-50 dark:text-stone-200 dark:hover:bg-stone-800"
                                        >
                                            <Ikon kelas="fa-solid fa-bell" />
                                            {s.notifikasi}
                                        </Link>
                                    </div>
                                    <div className="border-t border-stone-100 py-1.5">
                                        <button
                                            type="button"
                                            role="menuitem"
                                            disabled={keluar.processing}
                                            onClick={() => keluar.post('/logout')}
                                            className="flex w-full items-center gap-3 px-4 py-2 text-left text-sm text-stone-700 hover:bg-stone-50"
                                        >
                                            <i
                                                className="fa-solid fa-right-from-bracket shrink-0 text-lg"
                                                aria-hidden="true"
                                            />
                                            Keluar
                                        </button>
                                    </div>
                                </div>
                            ) : null}
                        </div>
                    </div>
                </header>
                {tataLetak === 'topnav' || tataLetak === 'hybrid' ? (
                    <nav
                        aria-label="Menu atas"
                        className="flex gap-1 overflow-x-auto border-b border-stone-200 bg-white px-4 py-2 dark:border-stone-800 dark:bg-stone-900"
                    >
                        {saring(SEMUA_ITEM_NAV).map((item) => {
                            const aktif = page.url === item.href || page.url.startsWith(`${item.href}?`);
                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    className={`group/nav flex shrink-0 items-center gap-2 rounded-lg px-3 py-1.5 text-sm whitespace-nowrap ${
                                        aktif
                                            ? 'bg-gradient-to-r from-teal-600 to-cyan-600 font-semibold text-white shadow-md shadow-teal-600/40'
                                            : 'text-stone-900 hover:bg-stone-100 hover:text-black dark:text-stone-100 dark:hover:bg-stone-800 dark:hover:text-white'
                                    }`}
                                >
                                    <Ikon kelas={item.ikon} />
                                    {labelItem(item)}
                                </Link>
                            );
                        })}
                    </nav>
                ) : null}
                <main
                    className={`${kontainer === 'terbatas' ? 'mx-auto max-w-7xl ' : ''}w-full px-4 py-4 sm:px-6 sm:py-6`}
                >
                    {children}
                </main>
            </div>

            {pintasanTerbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 px-4 py-4"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) setPintasanTerbuka(false);
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label={s.pintasan}
                        className="flex max-h-[calc(100vh-2rem)] w-full max-w-md flex-col overflow-hidden rounded-xl bg-white shadow-2xl dark:bg-stone-900"
                    >
                        <div className="flex items-center justify-between gap-3 border-b border-stone-100 px-5 py-4 dark:border-stone-800">
                            <h2 className="font-semibold">{s.pintasan}</h2>
                            <button
                                type="button"
                                onClick={() => setPintasanTerbuka(false)}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-base" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="overflow-y-auto px-5 py-2">
                            {[
                                { kunci: 'Ctrl K', label: s.pintasanCari },
                                { kunci: '/', label: s.pintasanFilter },
                                { kunci: 'N', label: s.pintasanTambah },
                                { kunci: '↑ ↓ + Enter', label: s.pintasanNavigasi },
                                { kunci: 'Esc', label: s.pintasanTutup },
                            ].map((baris) => (
                                <div
                                    key={baris.kunci}
                                    className="flex items-center justify-between gap-3 border-b border-stone-100 py-2.5 last:border-0 dark:border-stone-800"
                                >
                                    <span className="text-sm text-stone-600 dark:text-stone-300">{baris.label}</span>
                                    <kbd className="rounded border border-stone-300 bg-stone-100 px-1.5 py-0.5 text-[11px] font-medium text-stone-600 dark:border-stone-600 dark:bg-stone-800 dark:text-stone-300">
                                        {baris.kunci}
                                    </kbd>
                                </div>
                            ))}
                        </div>
                        <div className="flex items-center justify-end gap-2 border-t border-stone-100 px-5 py-4 dark:border-stone-800">
                            <button type="button" className={btnSecondary} onClick={() => setPintasanTerbuka(false)}>
                                {s.tutup}
                            </button>
                        </div>
                    </div>
                </div>
            ) : null}

            {menuTerbuka ? (
                <div
                    className="fixed inset-0 z-50 flex items-start justify-center bg-black/40 px-4 pt-[12vh]"
                    onMouseDown={(e) => {
                        if (e.target === e.currentTarget) tutupMenu();
                    }}
                >
                    <div
                        role="dialog"
                        aria-modal="true"
                        aria-label="Cari menu"
                        className="w-full max-w-lg overflow-hidden rounded-xl border border-stone-200 bg-white shadow-2xl dark:border-stone-800 dark:bg-stone-900"
                    >
                        <div className="flex items-center gap-2.5 border-b border-stone-100 px-4 dark:border-stone-800">
                            <i
                                className="fa-solid fa-magnifying-glass shrink-0 text-stone-400 text-base"
                                aria-hidden="true"
                            />
                            <input
                                autoFocus
                                value={kueri}
                                onChange={(e) => {
                                    setKueri(e.target.value);
                                    setIndeksAktif(0);
                                }}
                                onKeyDown={(e) => {
                                    if (e.key === 'ArrowDown') {
                                        e.preventDefault();
                                        setIndeksAktif((i) => Math.min(i + 1, hasilCari.length - 1));
                                    } else if (e.key === 'ArrowUp') {
                                        e.preventDefault();
                                        setIndeksAktif((i) => Math.max(i - 1, 0));
                                    } else if (e.key === 'Enter') {
                                        const item = hasilCari[indeksAktif];
                                        if (item) pilihMenu(item);
                                    } else if (e.key === 'Escape') {
                                        tutupMenu();
                                    }
                                }}
                                placeholder={s.pencarianPlaceholder}
                                aria-label={s.cariMenu}
                                className="w-full bg-transparent py-3.5 text-sm outline-none placeholder:text-stone-400"
                            />
                            <button
                                type="button"
                                onClick={tutupMenu}
                                aria-label={s.tutup}
                                className="cursor-pointer rounded-md p-1 text-stone-400 hover:bg-stone-50 hover:text-stone-700 dark:hover:bg-stone-800"
                            >
                                <i className="fa-solid fa-xmark text-base" aria-hidden="true" />
                            </button>
                        </div>
                        <div className="max-h-[50vh] overflow-y-auto p-2">
                            {hasilCari.length > 0 ? (
                                <>
                                    <p className="px-2 pt-1.5 pb-1 text-[11px] font-semibold tracking-wider text-stone-400 uppercase">
                                        {s.halaman}
                                    </p>
                                    {hasilCari.map((item, i) => (
                                        <button
                                            key={item.href}
                                            type="button"
                                            onMouseEnter={() => setIndeksAktif(i)}
                                            onClick={() => pilihMenu(item)}
                                            className={`flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-left text-sm ${
                                                i === indeksAktif
                                                    ? 'bg-stone-100 text-stone-900 dark:bg-stone-800 dark:text-stone-50'
                                                    : 'text-stone-700 dark:text-stone-200'
                                            }`}
                                        >
                                            <Ikon kelas={item.ikon} />
                                            {labelItem(item)}
                                        </button>
                                    ))}
                                </>
                            ) : (
                                <p className="px-4 py-8 text-center text-sm text-stone-500">
                                    {isi(s.tidakAdaHasil, { kueri })}
                                </p>
                            )}
                        </div>
                    </div>
                </div>
            ) : null}
        </div>
    );
}
