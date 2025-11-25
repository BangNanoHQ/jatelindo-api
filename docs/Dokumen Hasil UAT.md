 

 

 

**Dokumen Hasil UAT**

**Transfer Dana Bank Mandiri**

 

 

 

**PT JATELINDO PERKASA ABADI**

 

 

 

 

 

**Jakarta, 2025**

   
 

| NO. DOKUMEN | : |   |  |  |  |  |
| :---- | :---- | :---- | :---- | :---- | :---- | :---- |
| STATUS DOKUMEN | : |   | MASTER |   | COPY |   NO: |
|   |   |   | TERKENDALI |   | TIDAK TERKENDALI |   |
| NOMOR REVISI | : |  00 |  |  |  |  |

   
 

| PT Jatelindo Perkasa Abadi | (Nama Mitra) |   |
| :---: | :---: | :---: |
|   |     |               |
|   |   |   |
|   |   |   |
|   |   |   |

   
   
   
   
   
   
   
   
   
 

| TEST CASE |  |  |  |  |
| :---: | ----- | :---: | :---: | :---: |
| ***NO*** | ***Test Case*** | ***Status*** | ***Test By*** | ***Test Date*** |
| ***Positive Test*** |  |  |  |  |
| 1 | *Login* |   |   |   |
| 2 | Balance Inquiry |   |   |   |
| 3 | History Transaksi |   |   |   |
| 4 | Inquiry |   |   |   |
| 5 | Transfer |   |   |   |
| 6 | Cek status |   |   |   |
| ***Negative Test*** |  |  |  |  |
| **1** | **Inquiry** |  |  |  |
| 1.1 | Memasukan data accountNo tidak sesuai |   |   |   |
| 1.2 | Memasukan data channelID tidak sesuai |   |   |   |
| 1.3 | Memasukkan accountNo inactive |   |   |   |
| 1.4 | Dormant account number (Inquiry) |   |   |   |
| **2** | **Transfer** |  |  |  |
| 2.1 | Melakukan Transfer dibawah batas minimum |   |   |   |
| 2.2 | Melakukan Transfer diatas batas maximum |   |   |   |
| 2.3 | Melakukan Transfer dengan token yang berbeda |   |   |   |
| 2.4 | Melakukan transfer menggunakan Tracenum yang sama dalam 1 hari |   |   |   |
| 2.5 | Dormant account number (Transfer) |   |   |   |
| 3 | **Cek Status** |  |  |  |
| 3.1 | Melakukan Cek Status dengan invalid traceNumber |   |   |   |
| 3.2 | Transfer Timeout, Cek Status Sukses |   |   |   |
| 3.3 | ransfer Timeout, Cek Status Timeout |   |   |   |
| 3.4 | Transfer Timeout, Cek Status Gagal |   |   |   |
| 3.5 | Transfer Late 120 Second, Cek Status Sukses |   |   |   |

   
   
   
   
   
   
   
   
   
   
   
   
   
   
Data Rekening Test  
   
Nomor rekening bank Mandiri : 1250010399080  
Nomor rekening bank BCA : 7890654041  
Nomor rekening bank BNI : 0449544599  
Nomor DANA: 081234000001  
   
Transfer  
Invalid account number : 1250010399081 (Mandiri)  
Inactive account number : 1250010399084 (Mandiri)  
Dormant account number (Inquiry) : 1250010399088 (Mandiri)  
Dormant account number (Transfer) : 1250010399089 (Mandiri)  
Transfer di bawah limit : 7890654041 (BCA) dgn nominal \< 5.000  
Transfer di atas limit : 7890654041 (BCA) dgn nominal \> 150.000.000  
   
Cek status  
Transfer Timeout, Cek Status Sukses : 1250010399082 (Mandiri)  
Transfer Timeout, Cek Status Timeout : 1250010399083 (Mandiri)  
Transfer Timeout, Cek Status Gagal : 1250010399087 (Mandiri)  
Transfer Late 120 Second, Cek Status Sukses : 1250010399086 (Mandiri)  
   
Top Up Ewallet  
Invalid/Inactive account number : 081234000007  
Transfer di atas limit : 081234000005

**Lampiran**  
   
**Positive Test**  
**1\.**	**Login**  
**2\.**	**Balance Inquiry**  
**3\.**	**History Transaksi**  
**4\.**	**Inquiry**  
**5\.**	**Transfer**  
**6\.**	**Cek status**

**Negative Test**  
**Inquiry**  
**1\.**	**Memasukan data accountNo tidak sesuai**  
**2\.**	**Nomor rekening tidak ditemukan**  
**3\.**	**Memasukan data channelID tidak sesuai**  
4\.	**Memasukkan accountNo inactive**

**Transfer**  
**1\.**	**Melakukan Transfer dibawah batas minimum**  
**2\.**	**Melakukan Transfer diatas batas maximum**  
**3\.**	**Melakukan Transfer dengan token yang berbeda**  
**4\.**	**Melakukan transfer menggunakan Tracenum yang sama dalam 1 hari**

**Cek Status**  
**1\.**	**Melakukan Cek Status dengan invalid traceNumber**  
   
   
   
   
   
   
