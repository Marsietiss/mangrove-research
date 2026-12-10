| kind | ms/frame | console instr | host instr (x) | legacy-mul guards (% host) | umin clamps | handle ops | selects | f16 conv | host wave ops / barriers / LDS ops | console wave size & cross-lane ops |
|---|---|---|---|---|---|---|---|---|---|---|
| vertex 7affbd5b + pixel 6318f669 | 0.343 | 1066 | 2846 (2.7) | 98 (14%) | 114 | 80 | 255 | 0 | 12 / 0 / 0 | 7affbd5b ? ; 6318f669 wave64 s.wqm_b64:1,readfirstlane:12 |
| mesh df4b2c77 + pixel d9fcb8a4 | 0.281 | 4393 | 13260 (3.0) | 559 (17%) | 554 | 213 | 1618 | 26 | 30 / 0 / 0 | df4b2c77 wave64 mbcnt_lo:1,readfirstlane:9,mbcnt_hi:1,s.barrier:2; d9fcb8a4 wave64 s.wqm_b64:8,readfirstlane:2,ds.swizzle:9 |
| cs f8425d3c | 0.274 | 555 | 11286 (20.3) | 0 (0%) | 19 | 28 | 1251 | 288 | 0 / 2 / 96 | f8425d3c wave64 LDS24 s.barrier:2 |
| cs 34fb51b8 | 0.272 | 1416 | 4040 (2.9) | 158 (16%) | 116 | 125 | 638 | 0 | 8 / 0 / 0 | 34fb51b8 wave32 readfirstlane:3 |
| cs 2dc364df | 0.241 | 1901 | 4791 (2.5) | 190 (16%) | 155 | 99 | 562 | 81 | 3 / 0 / 0 | 2dc364df wave32 readfirstlane:3 |
| mesh 89a62261 + pixel 6539386a | 0.185 | 6651 | 18907 (2.8) | 915 (19%) | 841 | 319 | 2223 | 54 | 105 / 0 / 0 | 89a62261 wave64 mbcnt_lo:1,readfirstlane:75,mbcnt_hi:1,s.barrier:2; 6539386a wave64 s.wqm_b64:4,ds.swizzle:27,readfirstlane:3 |
| mesh adc5c689 + pixel 64ea0f34 | 0.182 | 6418 | 18015 (2.8) | 873 (19%) | 803 | 315 | 2141 | 54 | 105 / 0 / 0 | adc5c689 wave64 mbcnt_lo:1,readfirstlane:75,mbcnt_hi:1,s.barrier:2; 64ea0f34 wave64 s.wqm_b64:4,ds.swizzle:27,readfirstlane:3 |
| mesh ff2afa5e + pixel 3084ebdc | 0.153 | 3245 | 9236 (2.8) | 424 (18%) | 420 | 165 | 1072 | 27 | 43 / 0 / 0 | ff2afa5e wave64 mbcnt_lo:1,readfirstlane:42,mbcnt_hi:1,s.barrier:2; 3084ebdc wave64 s.wqm_b64:2 |
| vertex 25ebc920 + pixel 48e74d16 | 0.145 | 3259 | 8145 (2.5) | 463 (23%) | 216 | 164 | 1078 | 37 | 30 / 0 / 0 | 25ebc920 wave64 readfirstlane:2; 48e74d16 wave32 *dpp:3,permlanex16:3,readlane:3,readfirstlane:25,s.ff1_i32:1 |
| mesh a6a6702e + pixel 43fc2af1 | 0.139 | 3013 | 9725 (3.2) | 379 (16%) | 457 | 183 | 1200 | 26 | 30 / 0 / 0 | a6a6702e wave64 mbcnt_lo:1,readfirstlane:9,mbcnt_hi:1,s.barrier:2; 43fc2af1 wave64 s.wqm_b64:8,readfirstlane:2,ds.swizzle:9 |
| cs 5a51983c | 0.134 | 15290 | 40287 (2.6) | 2038 (20%) | 1245 | 552 | 5590 | 258 | 49 / 0 / 0 | 5a51983c wave32 readfirstlane:22,*dpp:15,permlanex16:12,readlane:12,s.ff1_i32:13,mbcnt_lo:3,s.bcnt1_i32:1 |
| mesh 093c6454 + pixel 818a9a0e | 0.128 | 6019 | 17518 (2.9) | 415 (9%) | 854 | 219 | 2086 | 12 | 64 / 0 / 0 | 093c6454 wave64 mbcnt_lo:1,readfirstlane:7,mbcnt_hi:1,s.barrier:2; 818a9a0e wave64 s.wqm_b64:1,readfirstlane:22,*dpp:4,ds.swizzle:9 |
| cs 87df9971 | 0.128 | 3614 | 9144 (2.5) | 477 (21%) | 316 | 158 | 1003 | 16 | 30 / 0 / 0 | 87df9971 wave32 readfirstlane:26,*dpp:2,permlanex16:2,readlane:2,s.ff1_i32:2 |
| cs a53a7977 | 0.127 | 15551 | 48187 (3.1) | 2033 (17%) | 1246 | 551 | 8681 | 258 | 100 / 132 / 204 | a53a7977 wave64 LDS3 s.wqm_b64:1,readfirstlane:27,writelane:40,readlane:95,*dpp:10,permlanex16:10,s.ff1_i32:10 |
| cs 940c2635 | 0.124 | 2591 | 6220 (2.4) | 220 (14%) | 195 | 135 | 707 | 81 | 5 / 0 / 0 | 940c2635 wave32 readfirstlane:5 |
| cs f0c91b4d | 0.114 | 3119 | 6874 (2.2) | 272 (16%) | 181 | 88 | 871 | 3 | 11 / 5 / 11 | f0c91b4d wave64 s.wqm_b64:1,s.bcnt1_i32_b64:1,readfirstlane:1,*dpp:4 |
| cs 5cf00dc3 | 0.110 | 6177 | 13228 (2.1) | 574 (17%) | 255 | 136 | 2344 | 29 | 94 / 0 / 4 | 5cf00dc3 wave32 LDS2 s.ff1_i32:13,readlane:17,readfirstlane:14,*dpp:14,s.bcnt1_i32:20,permlanex16:8,mbcnt_lo:7,ds.bpermute:16 |
| mesh e448056c + pixel d7d7eef8 | 0.108 | 4730 | 14376 (3.0) | 584 (16%) | 622 | 237 | 1736 | 52 | 34 / 0 / 0 | e448056c wave64 mbcnt_lo:1,readfirstlane:11,mbcnt_hi:1,s.bcnt1_i32_b64:1,*dpp:1,permlanex16:1,readlane:2,s.barrier:2; d7d7eef8 wave64 s.wqm_b64:8,readfirstlane:2,ds.swizzle:9 |
| cs 2fe07814 | 0.084 | 17331 | 45592 (2.6) | 2346 (21%) | 1443 | 694 | 6150 | 277 | 52 / 0 / 8 | 2fe07814 wave32 LDS3 readfirstlane:33,writelane:11,readlane:36,*dpp:10,permlanex16:10,s.ff1_i32:10 |
| cs 915ed81e | 0.079 | 3614 | 9144 (2.5) | 477 (21%) | 316 | 158 | 1003 | 16 | 30 / 0 / 0 | 915ed81e wave32 readfirstlane:26,*dpp:2,permlanex16:2,readlane:2,s.ff1_i32:2 |
