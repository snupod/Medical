import { usePage } from '@inertiajs/react';

import { kamus } from '../../../../bahasa';
import { FormSoap, type HttOpsi } from '../../../../components/FormSoap';
import { PanelCppt, PanelObstetri, PanelPenilaian } from '../../../../components/PanelDomain';
import type { DataPasienUmum } from '../../../../components/Pelayanan';
import AppLayout from '../../../../layouts/AppLayout';
import type { SharedProps } from '../../../../types';

type BarisRecord = Record<string, unknown>;

interface Props {
    pelayanan: DataPasienUmum;
    soap_dokter: BarisRecord | null;
    so_perawat: BarisRecord | null;
    existing_diet_data: BarisRecord[];
    saved_icd10: { kode: string; nama: string; priority: string | null }[];
    saved_icd9: { kode: string; nama: string }[];
    tindakan_list_saved: { kode: string; nama: string; kategori: string; pelaksana: string; harga: string }[];
    obat_saved: BarisRecord[];
    norawat: string;
    jenis_diet: { id: number; nama: string }[];
    makanan: { id: number; nama: string }[];
    htt_pemeriksaan: HttOpsi[];
    pendaftaran_id: number | null;
}

export default function SoapBidanPemeriksaan(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <AppLayout>
            <div className="space-y-4">
                <h1 className="mt-2 text-2xl font-bold">{s.pemeriksaanBidan}</h1>
                <FormSoap
                    jenis="bidan"
                    pelayanan={props.pelayanan}
                    norawat={props.norawat}
                    soapTersimpan={props.soap_dokter}
                    soPerawat={props.so_perawat}
                    existingDiet={props.existing_diet_data}
                    tindakanSaved={props.tindakan_list_saved}
                    obatSaved={props.obat_saved}
                    savedIcd10={props.saved_icd10}
                    savedIcd9={props.saved_icd9}
                    httPemeriksaan={props.htt_pemeriksaan}
                    jenisDiet={props.jenis_diet}
                    makanan={props.makanan}
                />
                <PanelCppt pendaftaranId={props.pendaftaran_id} />
                <PanelPenilaian pendaftaranId={props.pendaftaran_id} />
                <PanelObstetri pendaftaranId={props.pendaftaran_id} />
            </div>
        </AppLayout>
    );
}
