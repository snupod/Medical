import { usePage } from '@inertiajs/react';

import { kamus } from '../../../../bahasa';
import { Flash } from '../../../../components/Controls';
import {
    HalamanPegawai,
    type BarisPegawai,
    type KartuStatistikData,
    type Opsi,
    type PilihanPegawai,
} from '../../../../components/Pegawai';
import AppLayout from '../../../../layouts/AppLayout';
import type { Paged, SharedProps } from '../../../../types';

interface Props extends PilihanPegawai {
    dokters: Paged<BarisPegawai>;
    poli: Opsi[];
    totalDokter: number;
    dokterVerifikasi: number;
    dokterBelumVerifikasi: number;
    dokterBulanIni: number;
}

export default function Dokter(props: Props) {
    const page = usePage<SharedProps>();
    const s = kamus[page.props.tampilan.bahasa];
    const { dokters, poli, posker, provinsi, kelamin, goldar, pernikahan, agama, pendidikan, suku, bangsa, bahasa } =
        props;

    const kartu: KartuStatistikData[] = [
        {
            label: s.totalDokter,
            nilai: props.totalDokter,
            ikon: 'fa-solid fa-user-doctor',
            wadahIkon: 'bg-teal-50 text-teal-700 dark:bg-teal-900/40 dark:text-teal-200',
        },
        {
            label: s.dokterTerverifikasi,
            nilai: props.dokterVerifikasi,
            ikon: 'fa-solid fa-user-check',
            wadahIkon: 'bg-sky-50 text-sky-700 dark:bg-sky-900/40 dark:text-sky-200',
        },
        {
            label: s.dokterBaruBulanIni,
            nilai: props.dokterBulanIni,
            ikon: 'fa-solid fa-user-plus',
            wadahIkon: 'bg-blue-50 text-blue-700 dark:bg-blue-900/40 dark:text-blue-200',
        },
        {
            label: s.dokterBelumVerifikasi,
            nilai: props.dokterBelumVerifikasi,
            ikon: 'fa-solid fa-user-clock',
            wadahIkon: 'bg-amber-50 text-amber-700 dark:bg-amber-900/40 dark:text-amber-200',
        },
    ];

    return (
        <AppLayout>
            <Flash />
            <HalamanPegawai
                jenis="dokter"
                endpoint="/sdm/dokter"
                judul={s.dokter}
                data={dokters}
                pilihan={{ posker, provinsi, kelamin, goldar, pernikahan, agama, pendidikan, suku, bangsa, bahasa }}
                poli={poli}
                kartu={kartu}
                bolehUbah={page.props.auth.permissions.includes('sdm.dokter')}
            />
        </AppLayout>
    );
}
