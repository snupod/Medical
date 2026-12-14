import { usePage } from '@inertiajs/react';

import { kamus } from '../../../../bahasa';
import {
    FormSoap,
    type HttOpsi,
    type IcdOpsi,
    type OdontogramOpsi,
    type TindakanOpsi,
} from '../../../../components/FormSoap';
import { PanelCppt, PanelOperasi, PanelPenilaian } from '../../../../components/PanelDomain';
import type { AlergiOpsi, DataPasienUmum, GcsOpsi } from '../../../../components/Pelayanan';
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
    existing_odontogram_data: OdontogramOpsi[];
    norawat: string;
    icd10: IcdOpsi[];
    icd9: IcdOpsi[];
    gcs_eye: GcsOpsi[];
    gcs_verbal: GcsOpsi[];
    gcs_motorik: GcsOpsi[];
    gcs_kesadaran: GcsOpsi[];
    alergi_data: AlergiOpsi[];
    tindakan: TindakanOpsi[];
    jenis_diet: { id: number; nama: string }[];
    makanan: { id: number; nama: string }[];
    htt_pemeriksaan: HttOpsi[];
    pendaftaran_id: number | null;
}

export default function SoapDokterPemeriksaan(props: Props) {
    const s = kamus[usePage<SharedProps>().props.tampilan.bahasa];
    return (
        <AppLayout>
            <div className="space-y-4">
                <h1 className="mt-2 text-2xl font-bold">{s.pemeriksaanDokter}</h1>
                <FormSoap
                    jenis="dokter"
                    pelayanan={props.pelayanan}
                    norawat={props.norawat}
                    soapTersimpan={props.soap_dokter}
                    soPerawat={props.so_perawat}
                    existingDiet={props.existing_diet_data}
                    tindakanSaved={props.tindakan_list_saved}
                    obatSaved={props.obat_saved}
                    existingOdontogram={props.existing_odontogram_data}
                    savedIcd10={props.saved_icd10}
                    savedIcd9={props.saved_icd9}
                    gcsEye={props.gcs_eye}
                    gcsVerbal={props.gcs_verbal}
                    gcsMotorik={props.gcs_motorik}
                    gcsKesadaran={props.gcs_kesadaran}
                    alergiData={props.alergi_data}
                    httPemeriksaan={props.htt_pemeriksaan}
                    jenisDiet={props.jenis_diet}
                    makanan={props.makanan}
                    tindakanOpts={props.tindakan}
                    icd10Opts={props.icd10}
                    icd9Opts={props.icd9}
                />
                <PanelCppt pendaftaranId={props.pendaftaran_id} />
                <PanelPenilaian pendaftaranId={props.pendaftaran_id} />
                <PanelOperasi pendaftaranId={props.pendaftaran_id} />
            </div>
        </AppLayout>
    );
}
