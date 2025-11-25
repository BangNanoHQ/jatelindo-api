## TECHNICAL DOCUMENT

### Application Programming Interface (API)

### Transfer Service

**Version 1.6**

**Jatelindo**
PT JATELINDO PERKASA ABADI
JL. SUNAN KALIJAGA BLOK K/5 No 63B,
RT 003/RW 001. KELURAHAN MELAWAI,
KEBAYORAN BARU - JAKARTA SELATAN.
12160

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

## HISTORY

| Date | Version | Description | Author |
|---|---|---|---|
| 22/03/2022 | 1.0 | First Release | PT Jatelindo Perkasa Abadi |
| 14/08/2023 | 1.1 | • Tambah daftar Channel Transfer<br>• Revisi url endpoint API | PT Jatelindo Perkasa Abadi |
| 29/04/2024 | 1.2 | • Penambahan field di inquiry response<br>dan transfer response (field customerAdmin) | PT Jatelindo Perkasa Abadi |
| 16/12/2024 | 1.3 | Penambahan List Response Code | PT Jatelindo Perkasa Abadi |
| 07/02/2025 | 1.4 | • Penambahan RC A90 :<br>UNAUTHORIZED_ACCESS | PT Jatelindo Perkasa Abadi |
| 10/07/2025 | 1.5 | • Penambahan RC S84:<br>NO_TRANSACTION | PT Jatelindo Perkasa Abadi |
| 31/07/2025 | 1.6 | • Penambahan Channel Id Ewallet<br>• Penambahan kolom 'Need Check Status' pada RC | PT Jatelindo Perkasa Abadi |

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

## Daftar Isi

| | |
|---|---|
| HISTORY | 2 |
| PREFACE | 4 |
| WORDS | 4 |
| List Channel Transfer... | 6 |
| Login.. | 8 |
| Balance Inquiry | 10 |
| Transaction History | 13 |
| Inquiry | 17 |
| Single Transfer | 20 |
| Transaction Status... | 24 |
| Response Code | ...27 |

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

## PREFACE

Transfer API adalah sebuah platform yang diterbitkan oleh Jatelindo, dan memiliki fungsi yang samadengan pindah buku dalam bank sebagai media transaksi yang sah, yang memiliki nilai setara dengan nilai uang tunai yang disetorkan ke bank dan uang yang disetorkan bukan merupakan titipan sebagaimana diatur dalam peraturan peraturan perundang-undangan sehingga tidak dijamin oleh Lembaga Penjamin Simpanan.

Transfer API dikembangkan menggunakan JSON (Javascript Object Notation) adalah format pertukaran data ringan yang digunakan untuk koneksi Host ke Host. Di Platform Transfer, partner / merchant dapat melakukan Login, melihat riwayat transaksi, melihat status transaksi, eksekusi transfer ke satu / banyak tujuan, serta melakukan pengecekan tujuan.

## WORDS

Berikut kata-kata yang digunakan dalam API sebagai hash untuk menghindari serangan manin-the-middle:

**\* Secret:**
Encryptencode (md5)
Example :65e9c860-611c-11ea-beb5-02425f43d8aa
Result :325f1d2c121f007547fcabaafcea1749

**\* RequestAuth:**
Parameter RequestAuth digunakan untuk menghitung hash untuk mencegah serangan man-in-the-middle, parameter ini disertakan dalam header semua panggilan API kecuali API Login.

SHA256From:

```
secret=[SECRET]/[PARAM_1]=[VALUE_1]/[PARAM_2]=[VALUE_2]/[PARAM_N]=[VALUE_N]
```

**\*Note:**

1.  PARAM harus ditempatkan dalam urutan abjad
2.  SECRET diberikan oleh JPA dan harus dihash MD5 terlebih dahulu

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

**Secret:**
Encryptencode(md5)

| | |
|---|---|
| Example | :65e9c860-611c-11ea-beb5-02425f43d8aa |
| Result | :325f1d2c121f007547fcabaafcea1749 |

**Example:**

```
secret=caa022e1fddf372d728e317a42f264db/amount=43000/description=IPLRT003/fullpayment=false/name=
Arie/referenceNumber=12345678/persistent=true/token=eyJhbGciOiJIUzI1NiJ9.eyJzdWliOiJBdXRob3JpemF0aW
9uliwiaXNzIjoiSIBBliwiZXhwIjoxNTU2MDkxNzczLCJqdGkiOiIxMTEyMTQzIn0.AsrpFzm0-34yvC0BNCJGg-
J57ziVA5fAHn7f8_X7aAw
```

**Result:**
`6c5c8232f4777a96ebc9961e61b5893be7ab30b9c736ae095365974d884ec108`

**BasicAuth:**
(Username: Password) harus dienkripsi dengan base64
Example:1112143:123456
Result :MTExMjE0MzoxMjM0NTY=

*\*Variabel dalam kurung harus dalam urutan yang tepat seperti yang dinyatakan di atas*

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

## List Channel Transfer

| Channel ID | Name |
|---|---|
| 1 | Fello |
| 2 | PT. BANK PERMATA Tbk. |
| 3 | PT. BANK MANDIRI Tbk. |
| 4 | PT. BANK CENTRAL ASIA Tbk. |
| 5 | PT. BNI 1946 (Persero) Tbk. |
| 6 | PT.BRI (Persero) Tbk. |
| 7 | PT BANK SYARIAH INDONESIA TBK |
| 8 | PT. BANK TABUNGAN NEGARA (Persero) |
| 9 | PT. BANK CIMB NIAGA Tbk. |
| 10 | PT BANK DANAMON INDONESIA Tbk |
| 11 | PT. BANK MEGA Tbk. |
| 12 | PT. ANZ PANIN BANK |
| 13 | PT. BANK ARTHA GRAHA INTERNASION |
| 14 | PT BANK HSBC INDONESIA |
| 15 | PT. BANK OCBC NISP Tbk. |
| 16 | PT. BANK UOB INDONESIA |
| 17 | PT. BANK TABUNGAN PENSIUNAN NASIONAL |
| 18 | PT. BANK MUAMALAT INDONESIA |
| 19 | PT. BUKOPIN |
| 20 | PT. BANK MANDIRI TASPEN |
| 21 | PT. BANK BCA SYARIAH |
| 22 | PT. Bank Panin Syariah |
| 23 | PT. BANK SYARIAH MEGA INDONESIA |
| 24 | PT BANK MAYBANK SYARIAH INDONESI |
| 25 | PT BANK ALADIN SYARIAH Tbk |
| 26 | PT. BPD NTB SYARIAH |
| 27 | PT BANK SYARIAH BUKOPIN |
| 28 | PT. BANK VICTORIA SYARIAH |
| 29 | PT. Bank Aceh Syariah |
| 30 | PT. BANK JAGO UNIT USAHA SYARIAH |
| 31 | PT. BANK PERMATA Tbk. SYARIAH |
| 32 | PT BANK DANAMON Tbk SYARIAH |
| 33 | PT. BTN (Persero) SYARIAH |
| 34 | PT. BPD DKI JAKARTA SYARIAH |
| 35 | PT. BANK JABAR BANTEN SYARIAH |
| 36 | BPD JATENG SYARIAH |
| 37 | BPD JATIM SYARIAH |
| 38 | PT BPD KALIMANTAN BARAT SYARIAH |
| 39 | BPD KALIMANTAN SELATAN SYARIAH |
| 40 | PT. BANK NIAGA Tbk. SYARIAH |
| 41 | PT BANK OCBC NISP TBK. SYARIAH |
| 42 | PT BPD SUMSEL DAN BABEL SYARIAH |
| 43 | PT BPD SUMUT SYARIAH |
| 44 | PT. BANK SINARMAS SYARIAH |
| 45 | PT BANK SULSELBAR SYARIAH |
| 46 | PT. BPD DIY SYARIAH |
| 47 | PT. BANK PEMBANGUNAN DAERAH BALI |
| 48 | THE ROYAL BANK OF SCOTLAND N.V. |
| 49 | PT. AGRONIAGA BANK |
| 50 | PT. BANK AKITA |
| 51 | PT. BANK ARTOS INDONESIA |
| 52 | PT. BANK KESAWAN |
| 53 | PT. BANK BUMI ARTA |
| 54 | PT. BANK BNP PARIBAS INDONESIA |
| 55 | BANK OF AMERICA, NA |
| 56 | BANK OF SCOTLAND PLC |
| 57 | MUFG BANK LTD |
| 58 | THE BoT MITSUBISHI UFJ LTD. |
| 59 | PT. BANK RESONA PERDANIA |
| 60 | PT. BANK HS 1906 |
| 61 | BPD SUMSEL DAN BABEL |
| 62 | PT. BANK BUMIPUTERA |
| 63 | PT. BANK BISNIS INTERNATIONAL |
| 64 | JPMORGAN CHASE BANK, NA |
| 65 | PT. BANK MUTIARA Tbk. |
| 66 | CITIBANK NA |
| 67 | PT. BANK CHINATRUST INDONESIA |
| 68 | PT. BANK DBS INDONESIA |
| 69 | DEUTSCHE BANK AG |
| 70 | PT. BANK FAMA INTERNATIONAL |
| 71 | PT. BANK AGRIS |
| 72 | PT. BANK GANESHA |
| 73 | BANK HANA |
| 74 | PT. ALLO BANK INDONESIA, TBK |
| 75 | THE HONGKONG AND SHANGHAI BC (HSBC) |
| 76 | PT. BII Tbk. |
| 77 | PT. BANK ICBC INDONESIA |
| 78 | PT. BANK SBI INDONESIA |
| 79 | PT. BANK INA PERDANA |
| 80 | PT. BANK JASA JAKARTA |
| 82 | PT Bank Dinar Indonesia Tbk |
| 83 | PT.ANGLOMAS INTERNATIONAL BANK |
| 84 | LLOYDS BANK PLC |
| 85 | INDONESIA EXIMBANK |
| 86 | PT. BANK MASPION INDONESIA |
| 87 | PT. BANK MAYAPADA |
| 88 | PT. BANK MAYORA INDONESIA |
| 89 | BANK CHINA CONSTRUCTION BANK IND |
| 90 | PT. BANK MESTIKA DHARMA |
| 91 | PT BANK SHINHAN INDONESIA |
| 92 | PT. BANK MITRANIAGA |
| 93 | PT. BANK MIZUHO INDONESIA |
| 94 | PT. BANK NUSANTARA PARAHYANGAN |
| 95 | PT. BANK PEMBANGUNAN DAERAH BALI |
| 96 | PT. BPD BANTEN, Tbk |
| 97 | PT. BPD BENGKULU |
| 98 | PT.BANK PEMBANGUNAN DAERAH PAPUA |
| 99 | PT. BANK JABAR DAN BANTEN |
| 100 | PT. BPD JAWA TENGAH |
| 101 | PT.BANK PEMBANGUNAN DAERAH JAMBI |
| 102 | BPD JATIM |
| 103 | PT.BPD KALIMANTAN BARAT |
| 104 | PT. BPD KALTENG |
| 105 | BPD KALIMANTAN SELATAN |
| 106 | PT.BPD KALTIM DAN KALTARA |
| 107 | BPD LAMPUNG |
| 108 | PT. BPD MALUKU DAN MALUKU UTARA |
| 109 | PT. BANK PEMBANGUNAN DAERAH NTB |
| 110 | BPD NUSA TENGGARA TIMUR |
| 111 | PT.BANK PEMBANGUNAN DAERAH RIAU |
| 112 | BPD SUMATERA BARAT |
| 113 | BPD SUMATERA UTARA |
| 114 | PT.BPD SULAWESI TENGAH |
| 115 | PT.BPD SULAWESI TENGGARA |
| 116 | PT BPD SULAWESI SELATAN |
| 117 | BPD SULAWESI UTARA |
| 118 | PT. BANK PEMBANGUNAN DAERAH DIY |
| 119 | PT. BANK PAN INDONESIA Tbk. (PAN |
| 120 | PT. BANK PURBA DANARTA |
| 121 | PT BANK RABOBANK INTERNATIONAL |
| 122 | PT. BANK ROYAL INDONESIA |
| 123 | PT. BANK SINARMAS |
| 124 | STANDARD CHARTERED BANK |
| 125 | PT BANK SEABANK INDONESIA |
| 126 | PT. BANK SWADESI Tbk. |
| 127 | PT. BII Tbk. SYARIAH |
| 128 | THE HONGKONG AND SHANGHAI BC (HS |
| 129 | PT.BPD KALTIM DAN KALTARA UUS |
| 130 | BPD SUMATERA BARAT UUS |
| 131 | WISE EUROPE S A |
| 132 | PT. BANK VICTORIA INTERNATIONAL |
| 133 | PT. BANK YUDHA BHAKTI |
| 134 | PT. BANK DIPO INTERNATIONAL |
| 135 | PT. BPD DKI JAKARTA |
| 136 | PT. BANK COMMONWEALTH |
| 137 | PT. BANK INDEX SELINDO |
| 138 | Bank of China (Hongkong) Limited |
| 139 | THE BANGKOK BANK PCL |
| 140 | PT. BANK MULTI ARTA SENTOSA TBK |
| 141 | PT. BANK CAPITAL INDONESIA |
| 901 | DANA |
| 902 | SHOPEEPAY |
| 903 | GOPAY |
| 904 | OVO |

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

## Login

Login adalah API pertama yang digunakan oleh Partner / Merchant. API login merespons berupa Token yang akan digunakan untuk memanggil API lainnya. Token memiliki jumlah masa pakai yang terbatas, Untuk itu Partner / Merchant harus memulai kembali API login untuk mendapatkan token baru.

Berikut sequence diagram login:

[Image: Sequence Diagram Login]

**Configuration:**

**Endpoint**
`https://dev-transferonline.fello.id: 14991/Host/Transfer/Session/Login`

**Method**
POST

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

**Request Parameter:**

| ParamName | Location | Description |
|---|---|---|
| APIKey | Header | APIKey given by JPA |
| Authorization | Header | Basic auth using username and password given by JPA |

**Request Example:**

```curl
curl --location --request POST 'https://dev-
transferonline.fello.id: 14991/Api/Host/Transfer/Session/Login'\
--header'Content-Type: application/x-www-form-urlencoded'\
--header 'APIKey: 108cd747dd59042b4b950635959b610df"\
--header'Authorization: Basic MTExMjAwNzoxMjM0NTY='
```

**Response Example:**

```json
{
  "LoginResponse": [
    {
      "token": "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJBdXRob3JpemF0aW9uIiwiaXNzIjoiSlBBIiwiZXhwIjoxNjg4ODAyOTA1LCJqdGkiOiIxMTEyMDA3In0.g40h60C5j0p26UEyVRrhENifWa8mNloU-RruRvtft6Q"
    }
  ],
  "status": {
    "responseCode": "A00",
    "message": "PROCESSED",
    "description": "Transaction completed"
  }
}
```

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

## Balance Inquiry

API Balance Inquiry digunakan untuk melihat saldo deposit Partner yang tersedia bagi Partner dalam melakukan Transaksi Transfer.

Berikut sequence diagram balance inquiry:

[Image: Sequence Diagram Balance Inquiry]

**Configuration:**

**Endpoint**
`https://dev-transferonline.fello.id: 14991/Host/Transfer/Account/BalanceInquiry`

**Method**
POST

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

**Request Parameter:**

| ParamName | Location | Description |
|---|---|---|
| APIKey | Header | APIKey given by JPA |
| RequestAuth | Header | SecurityHash \*seerequestAuthbelow |
| token | Header | Session Token seeLoginAPI |

**Request Example:**

```curl
curl --location --request POST'https://dev-
transferonline.fello.id:14991/Api/Host/Transfer/Account/BalanceInquiry
--header 'Content-Type: application/x-www-form-urlencoded' \
--header 'APIKey: 108cd747dd59042b4b950635959b610df' \
--header 'RequestAuth:
cf99bd1449b25243a52adedfda495a393df10ebf105dd93571d253891711c49fl' \
--header 'Authorization: Bearer
eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJBdXRob3JpemF0aW9uIiwiaXNzIjoiSlBBIiwiZXhwIjoxNjg4NzI5NTE4LCJqdGkiOiIxMTEyMDA3In0.IEmteSPHl-Fvmsh-cqVzTinqL26Bkxw1Hv41DygYck8'
```

**ResponseExample:**

```json
{
  "BalanceInquiryResponse": [
    {
      "accountBalance": "Rp.18.494.716,00",
      "reservedAmount": "Rp.-1.532.555,00",
      "member": {
        "name": "Merchant JPA",
        "username": "1112007"
      },
      "account": {
        "name": "Rekening Pooling Partner",
        "id": "3"
      }
    }
  ],
  "status": {
    "responseCode": "A00",
    "message": "PROCESSED",
    "description": "Transaction completed"
  }
}
```

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

## Transaction History

API Transaction History digunakan untuk melihat riwayat transaksi partner API H2H Transfer yang ditentukan dan sudah terintegrasi dengan Sistem Transfer.

Berikut sequence diagram Transaction History:

[Image: Sequence Diagram Transaction History]

**Configuration:**

| | |
|---|---|
| Endpoint | `https://dev-transferonline.fello.id:14991/Host/Transfer/Account/TransactionHistory` |
| Method | POST |

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

**Request Parameter:**

| ParamName | Location | Description |
|---|---|---|
| APIKey | Header | APIKeydiberikan olehJPA |
| Authorization | Header | Session Token seeLoginAPI |
| fromDate | Body | Start Date |
| toDate | Body | End Date |

**Request Example:**

```curl
curl --location --request POST 'https://dev-
transferonline.fello.id:14991/Api/Host/Transfer/Account/Transaction History \
--header'APIKey: 108cd747dd59042b4b950635959b610df\' " \
--header 'Content-Type: application/x-www-form-urlencoded' \
--header 'Authorization: Bearer
eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJBdXRob3JpemF0aW9uIiwiaXNzIjoiSlBBIiwiZXhwIjoxNjQ3MzMxNTE4LCJqdGkiOiIxMTEyMDA3In0.tz_1OdcCMZ-FIaOxhTVeLMr6rpCLOjeTiS971cQJ-yI'
--data-urlencode 'formDate=2021-07-16' \
--data-urlencode 'toDate=2021-07-17'
```

**ResponseExample:**

```json
{
  "TransactionHistoryResponse": [
    {
      "amount": "-3500.00",
      "traceNumber": "dc1d6b1d2efa28774d882338d8b9f3cd7dba8078106",
      "transactionNumber": "2021071615472141100297075",
      "transactionDate": "2021-07-16T15:47:21+07:00",
      "description": "Disbursement Fee",
      "transactionType": {
        "name": "Disbursement"
      },
      "sourceAccount": {
        "name": "Merchant JPA",
        "username": "1112007"
      },
      "destinationAccount": {
        "name": "Jatelindo",
        "username": "jpa"
      }
    },
    {
      "amount": "-1000000.00",
      "traceNumber": "99819839993",
      "transactionNumber": "2021071615472141700682602",
      "transactionDate": "2021-07-16T15:47:21+07:00",
      "description": "Topup Member eMoney",
      "transactionType": {
        "name": "Disbursement"
      },
      "sourceAccount": {
        "name": "Merchant JPA",
        "username": "1112007"
      },
      "destinationAccount": {
        "name": "Bank Permata",
        "username": "2001274"
      }
    }
  ],
  "status": {
    "responseCode": "A00",
    "message": "PROCESSED",
    "description": "Transaction completed"
  }
}
```

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

## Inquiry

API Inquiry berfungsi untuk melakukan pengecekan nomor tujuan transfer yang dilakukan oleh Partner/ Merchant dengan menggunakan parameter nomor rekening tujuan yang ditentukan oleh Partner/ Merchant.

Berikut sequence diagram Inquiry :

[Image: Sequence Diagram Inquiry]

**Configuration:**

**Endpoint**
`https://dev-transferonline.fello.id: 14991/Host/Transfer/Transaction/Inquiry`

**Method**
POST

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

**Request Parameter:**

| Param Name | Location | Attribute | Description |
|---|---|---|---|
| APIKey | Header | Mandatory | API Key diberikan oleh JPA |
| RequestAuth | Header | Mandatory | Security Hash see requestAuth below |
| token | Header | Mandatory | Bearer + Session Token see Login API |
| accountNo | data-urlencode | Mandatory | Nomor Rekening Tujuan yang akan dicek |
| amount | data-urlencode | Mandatory | Nominal Transaksi saat melakukan transfer |
| channelld | data-urlencode | Mandatory | Kode Layanan yang digunakan untuk melakukan transfer |
| description | data-urlencode | Conditional | Deskripsi transaksi transfer |
| phoneNo | data-urlencode | Mandatory | Nomor Hp Tujuan yang akan ditransfer |
| name | data-urlencode | Mandatory | Nama Tujuan yang akan ditransfer |
| email | data-urlencode | Conditional | Email Tujuan yang akan ditransfer |

**Request Example:**

```curl
curl --location --request POST'https://dev-
transferonline.fello.id: 14991/Api/Host/Transfer/Transaction/Inquiry\
--header'APIKey:108cd747dd59042b4b950635959b610df\
--header 'RequestAuth: af88529a74c01efbc1d67e618700f49ae035a33ed1a4b32c80e267afedca8dbd'\
--header 'Content-Type: application/x-www-form-urlencoded' \
--header 'Authorization: Bearer
eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJBdXRob3JpemF0aW9uIiwiaXNzIjoiSlBBIiwiZXhwIjoxNjg4NzI5NTE4LCJqdGkiOiIxMTEyMDA3In0.IEmteSPHl-Fvmsh-cqVzTinqL26Bkxw1Hv41DygYck8'\
--data-urlencode 'accountNo=5230258581'\
--data-urlencode 'amount=10000' \
--data-urlencode 'channelID=4' \
--data-urlencode 'description=testing PAT' \
--data-urlencode 'phoneNo=08118503483' \
--data-urlencode 'name=Fikri Ilyas' \
--data-urlencode 'email=fikri@email.com'
```

**Response Example:**

```json
{
  "inquiryInfo": {
    "accountName": "CATUR NUGROHO",
    "accountNo": "140397",
    "bankName": "BANK CENTRAL ASIA",
    "customerAdmin": "6500"
  },
  "referenceID": "122a8810-a939-11ec-89ec-024290aa468c",
  "status": {
    "responseCode": "A00",
    "message": "PROCESSED",
    "description": "Transaction completed"
  }
}
```

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

## Single Transfer

API Single Transfer berfungsi untuk melakukan transaksi transfer yang dilakukan oleh Partner/ Merchant dengan menggunakan parameter transaction Number, nominal, nama, dan email tujuan yangditentukan oleh Partner/ Merchant.

Berikut sequence diagram single transfer :

[Image: Sequence Diagram Single Transfer]

**Configuration:**

| | |
|---|---|
| Endpoint | `https://dev-transferonline.fello.id:14991/Host/Transfer/Transaction/SingleTransfer` |
| Method | POST |

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

**Request Parameter:**

| Param Name | Location | Attribute | Description |
|---|---|---|---|
| APIKey | Header | Mandatory | API Key diberikan oleh JPA |
| RequestAuth | Header | Mandatory | Security Hash see requestAuth below |
| Authorization | Header | Mandatory | Bearer + Session Token see Login API |
| accountNo | data-urlencode | Mandatory | Nomor Rekening Tujuan yang akan dicek |
| traceNumber | Data-urlencode | Mandatory | Kode unik yang ditetapkan partner untuksetiap transaksi |
| amount | data-urlencode | Mandatory | Nominal Transaksi saat melakukan transfer |
| channelld | data-urlencode | Mandatory | Kode Layanan yang digunakan untuk melakukan transfer |
| description | data-urlencode | Conditional | Deskripsi transaksi transfer |
| phoneNo | data-urlencode | Mandatory | Nomor Hp Tujuan yang akan ditransfer |
| name | data-urlencode | Mandatory | Nama Tujuan yang akan ditransfer |
| email | data-urlencode | Conditional | Email Tujuan yang akan ditransfer |

**Request Example:**

```curl
curl --location --request POST'https://dev-
transferonline.fello.id: 14991/Api/Host/Transfer/Transaction/Single Transfer\
--header 'Content-Type: application/x-www-form-urlencoded' \
--header'APIKey:108cd747dd59042b4b950635959b610df\
--header 'RequestAuth: 96e6ef6dae660bd23c9ad0da596759d4f4f4f10eb8d3bcaf89775f3d68b05241' \
--header 'Authorization: Bearer
eyJhbGciOiJlUzI1NiJ9.eyJzdWliOiJBdXRob3JpemF0aW9uliwiaXNzIjoiSlBBliwiZXhwljoxNjg4NzI5NTE4LCJq
dGkiOiIxMTEyMDA3In0.IEmteSPHI-Fvmsh-cqVzTinqL26Bkxw1Hv41DygYck8' \
--data-urlencode 'accountNo=701075323' \
--data-urlencode 'traceNumber=201804102109126221250' \
--data-urlencode 'amount=35111' \
--data-urlencode 'channelID=2' \
--data-urlencode 'description=testing' \
--data-urlencode 'phoneNo=08118503483' \
--data-urlencode 'name=Fikri Ilyas' \
--data-urlencode 'email=fikri@email.com'
```

**Response Example:**

```json
{
  "DisbursementResponse": [
    {
      "transactionType": {
        "name": "Disbursement"
      },
      "traceNumber": "201804102109126221666",
      "transactionNumber": "2022032123591163900596096",
      "sourceAccount": {
        "fromName": "Merchant JPA",
        "fromUsername": "1112007"
      },
      "destinationAccount": {
        "accountNo": "701075323",
        "bankName": "Bank Permata"
      },
      "customerAdmin": "6500"
    }
  ],
  "status": {
    "responseCode": "A01",
    "message": "REQUESTED",
    "description": "Transaction received"
  }
}
```

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

## Transaction Status

API Transaction Status berfungsi untuk melihat status dari transaksi yang dilakukan oleh Partner/ Merchant dengan menggunakan parameter transactionNumber yang ditentukan.

Berikut sequence diagram transaction status :

[Image: Sequence Diagram Transaction Status]

**Configuration:**

**Endpoint**
`https://dev-transferonline.fello.id: 14991/Host/Transfer/Transaction/Status`

**Method**
POST

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

**Request Parameter:**

| ParamName | Location | Description |
|---|---|---|
| APIKey | Header | APIKeydiberikan olehJPA |
| RequestAuth | Header | SecurityHash seerequestAuthbelow |
| token | Header | Bearer + Session Token seeLoginAPI |
| traceNumber | Body | Kode unik yang ditetapkan partner untukssetiap transaksi |

**Request Example:**

```curl
curl --location --request POST 'http://dev-transferonline.fello.id:14991/Host/Transfer/Transaction/Status

'\
--header 'APIKey: {{api.key}}' \
--header 'RequestAuth: 947e05735e50ee9cfcbfcedc23ae8bd9218008e4a05a0c2794f86b6601b24648' \
--header 'Authorization: Bearer
eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJBdXRob3JpemF0aW9uIiwiaXNzIjoiSlBBIiwiZXhwIjoxNjg4NzI5NTE4LCJqdGkiOiIxMTEyMDA3In0.IEmteSPHl-Fvmsh-cqVzTinqL26Bkxw1Hv41DygYck8'

--data-urlencode'traceNumber=20180410210912622396999'
```

**Response Example:**

```json
{
  "TransactionStatusResponse": [
    {
      "traceNumber": "201804102109126221260",
      "transactionNumber": "2021110222552316200330941",
      "transactionState": "PROCESSED",
      "transactionDate": "2021-11-02T22:55:23+07:00",
      "description": "Account No : 140397 - UAT"
    }
  ],
  "status": {
    "responseCode": "A00",
    "message": "PROCESSED",
    "description": "Transaction completed"
  }
}
```

-----

| | | | |
|---|---|---|---|
| Project | Transfer Service (API) | | |
| Author | PT. JATELINDO PERKASA ABADI | Document Status | Release |
| Document version | 1.6 | Document No | DT-Transfer Service (API) Ver1.6.31072025 |

## Response Code

| RC | Message | Description | Need Check Status |
|---|---|---|---|
| A00 | PROCESSED | Transaksi Sukses | N |
| A01 | REQUESTED | Transaction Received | Y |
| P16 | DUPLICATE TRANSACTION | Duplicate transaction entry | N |
| T40 | TRANSACTION\_FAILED | Transaksi Gagal | N |
| T40 | TRANSACTION\_BLOCKED | Blocked by bank, too many request | N |
| S14 | INACTIVE ACCOUNT | Nomor rekening tidak aktif | N |
| T18 | TRANSACTION\_AMOUNT\_ABOVE\_LIMIT | Nominal transaksi kurang dari minimum atau lebih dari maksimum | N |
| T40 | TRANSACTION FAILED | Beneficiary name is not same | N |
| T16 | TRANSACTION\_AMOUNT\_BELOW\_LIMIT | Nominal transaksi kurang dari minimum atau lebih dari maksimum | N |
| T40 | TRANSACTION REJECTED | Transaction reject by destination bank | N |
| T40 | TRANSACTION\_FAILED | Transaction failed from bank | N |
| S14 | INVALID ACCOUNT | Nomor rekening tidak ditemukan | N |
| E99 | UNKNOWN\_ERROR | Unknown Error | Y |
| E18 | TIMEOUT | Timeout | Y |
| A90 | UNAUTHORIZED\_ACCESS | We cannot authorize you, please check your authorization | N |
| S84 | NO_TRANSACTION | No transaction found for the specified transaction | N |