window.BENCHMARK_DATA = {
  "lastUpdate": 1798536847287,
  "repoUrl": "https://github.com/LimeChain/surfpool",
  "entries": {
    "surfpool throughput": [
      {
        "commit": {
          "author": {
            "email": "micaiahreid@gmail.com",
            "name": "Micaiah Reid",
            "username": "MicaiahReid"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "1fab002b559c5b5345cf92766b50ba1418d9f1c1",
          "message": "ci: add RPC throughput regression benchmarks (#951)",
          "timestamp": "2026-11-23T15:53:13-05:00",
          "tree_id": "80fa374594f57bbdce2b448163efa2c066165f95",
          "url": "https://github.com/LimeChain/surfpool/commit/1fab002b559c5b5345cf92766b50ba1418d9f1c1"
        },
        "date": 1795509991745,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 104.1,
            "range": "103.7..104.5",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 8355.4,
            "range": "8289.9..8419.7",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1656.7,
            "range": "1602.3..1659.8",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1622.2733052054894,
            "range": "1562.7..1623.8",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 1691.4,
            "range": "1675.2..1693.3",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1650.993053492507,
            "range": "1626.5..1653.3",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bakasura@abv.bg",
            "name": "bakasura980",
            "username": "bakasura980"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "309014210db043b30b31f859b468ae4ef3fd60d8",
          "message": "feat(scenarios): add GoonFi support - state templates & presets (#965)\n\nCo-authored-by: Georgi Petroff <102983346+92Infinitus92@users.noreply.github.com>",
          "timestamp": "2026-11-24T13:46:28-05:00",
          "tree_id": "bcc8f259ff6d156b5c42f9bad82e2bad7fdf3122",
          "url": "https://github.com/LimeChain/surfpool/commit/309014210db043b30b31f859b468ae4ef3fd60d8"
        },
        "date": 1795599098953,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 110.1,
            "range": "107.2..110.3",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 9416.5,
            "range": "9358.8..9476.6",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1726,
            "range": "1724.5..1739.5",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1687.7043322201232,
            "range": "1687.5..1702.0",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 1776.6,
            "range": "1766.6..1778.2",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1727.4416597721129,
            "range": "1719.7..1731.2",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "aryansputta@gmail.com",
            "name": "Aryan Putta",
            "username": "aryanputta"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e9fb8ff46d4aa2b98bf599abfba56aae490fd17c",
          "message": "fix(mcp): reject overflowing token balance amounts (#919)",
          "timestamp": "2026-11-25T09:41:02-05:00",
          "tree_id": "e2ecc1b116c9cee9f61de6a6b127ad1b6cb1f7f5",
          "url": "https://github.com/LimeChain/surfpool/commit/e9fb8ff46d4aa2b98bf599abfba56aae490fd17c"
        },
        "date": 1795618683892,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 106.1,
            "range": "105.3..109.5",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 8464.5,
            "range": "8439.7..8481.2",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1662.3,
            "range": "1634.2..1664.8",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1626.4036682215356,
            "range": "1600.5..1629.0",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 1682.5,
            "range": "1679.0..1701.3",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1642.0170622577527,
            "range": "1633.0..1666.6",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "41898282+github-actions[bot]@users.noreply.github.com",
            "name": "github-actions[bot]",
            "username": "github-actions[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "927ddbebe5892fd3053692fd179b6eb36fa218fb",
          "message": "chore(release): publish v1.8.0 (#976)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-25T16:33:11-05:00",
          "tree_id": "f00ac4e7bdd23bb11d60157d8a63b9834930b297",
          "url": "https://github.com/LimeChain/surfpool/commit/927ddbebe5892fd3053692fd179b6eb36fa218fb"
        },
        "date": 1795686414169,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 129,
            "range": "119.4..131.4",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 11500,
            "range": "11095.2..11595.2",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1990.8,
            "range": "1952.5..1997.9",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1942.2126726066697,
            "range": "1906.2..1949.9",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2015.6,
            "range": "2013.5..2035.0",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1965.774004389058,
            "range": "1964.6..1991.3",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "102983346+92Infinitus92@users.noreply.github.com",
            "name": "Georgi Petroff",
            "username": "92Infinitus92"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2dac6b535ddbe5bf22427b23ad7be3418ec9e968",
          "message": "feat(scenarios): rework Orca Whirlpool support - state templates by pool address (#982)",
          "timestamp": "2026-12-01T10:17:22-05:00",
          "tree_id": "1ffd7d1f9c9841ff00331bc2f716d2f4cb783ba4",
          "url": "https://github.com/LimeChain/surfpool/commit/2dac6b535ddbe5bf22427b23ad7be3418ec9e968"
        },
        "date": 1796198433082,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 151.4,
            "range": "147.9..151.7",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 11620.4,
            "range": "11505.0..11743.2",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1999.1,
            "range": "1953.1..2030.8",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1954.4982032419543,
            "range": "1907.7..1977.3",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2063.3,
            "range": "2050.7..2079.1",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 2020.262402169356,
            "range": "2002.3..2032.1",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "41898282+github-actions[bot]@users.noreply.github.com",
            "name": "github-actions[bot]",
            "username": "github-actions[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "ea8fda57ccdfccda898c51e6ae32dd5ecde548c6",
          "message": "chore(release): publish v1.9.0 (#984)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-02T16:43:39-05:00",
          "tree_id": "b62857cfb598a4e1e0c5c3c80a4027e2303a5b14",
          "url": "https://github.com/LimeChain/surfpool/commit/ea8fda57ccdfccda898c51e6ae32dd5ecde548c6"
        },
        "date": 1796291440137,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 103.8,
            "range": "101.9..108.4",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 8377.3,
            "range": "8351.4..8475.4",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1653.3,
            "range": "1648.6..1668.1",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1618.2880735851993,
            "range": "1611.3..1629.7",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 1702.1,
            "range": "1667.8..1703.7",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1656.1821868787606,
            "range": "1619.5..1663.2",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "160472666+NikkiAung@users.noreply.github.com",
            "name": "Aung Nanda Oo",
            "username": "NikkiAung"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "679d776b10c7bfad6a831c57dc153891e0afc5b0",
          "message": "refactor(core,mcp): remove idle expiry (#946)\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-03T22:52:29-05:00",
          "tree_id": "bbdce592d778b718b44ba9bfda911d6f2d625fac",
          "url": "https://github.com/LimeChain/surfpool/commit/679d776b10c7bfad6a831c57dc153891e0afc5b0"
        },
        "date": 1796371607498,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 107.3,
            "range": "103.1..109.3",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 8511.1,
            "range": "8072.5..8521.5",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1676.5,
            "range": "1617.9..1680.3",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1637.6943605979195,
            "range": "1581.9..1638.5",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 1695.5,
            "range": "1660.0..1713.2",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1657.6269929855869,
            "range": "1616.5..1676.5",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "micaiahreid@gmail.com",
            "name": "Micaiah Reid",
            "username": "MicaiahReid"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "fc08f77988a971b20134956451cc5cccdd3c3eb1",
          "message": "ci: use pull_request for PR title checks (#998)",
          "timestamp": "2026-12-04T16:47:30-05:00",
          "tree_id": "6f8b5d37659b82c1bd9efc1022d82100c0ac60f6",
          "url": "https://github.com/LimeChain/surfpool/commit/fc08f77988a971b20134956451cc5cccdd3c3eb1"
        },
        "date": 1796639119761,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 107,
            "range": "106.0..107.1",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 8449.6,
            "range": "8048.0..8476.1",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1678.2,
            "range": "1659.4..1680.6",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1636.7964216252617,
            "range": "1617.9..1637.9",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 1699.1,
            "range": "1697.2..1724.5",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1662.2863459891307,
            "range": "1654.7..1687.4",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "micaiahreid@gmail.com",
            "name": "Micaiah Reid",
            "username": "MicaiahReid"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "afa78355f80283aa3b655ddb15e0a588ea2efe5c",
          "message": "fix(cli/core/sdk/types): bound snapshot downloads and allow locking snapshotSubscribe (#1006)",
          "timestamp": "2026-12-07T15:49:45-05:00",
          "tree_id": "c9dcf5fec97b36fe0658a9e5a2dec9bdd3999837",
          "url": "https://github.com/LimeChain/surfpool/commit/afa78355f80283aa3b655ddb15e0a588ea2efe5c"
        },
        "date": 1796717634360,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 133.3,
            "range": "132.9..134.0",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 11495.8,
            "range": "11380.2..11642.7",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 2031,
            "range": "2004.6..2034.0",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1986.5933071210195,
            "range": "1960.5..1989.8",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2051.7,
            "range": "2047.1..2056.7",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 2002.337017251039,
            "range": "1996.5..2012.0",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "aryansputta@gmail.com",
            "name": "Aryan Putta",
            "username": "aryanputta"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7a7c445c4e8b4bcfbeb5e8f56b5a5b84139085f2",
          "message": "fix(mcp): stop Surfnet port scan on overflow (#920)",
          "timestamp": "2026-12-08T13:24:18-05:00",
          "tree_id": "746c480ed745650519239a1e399ce2686aa8d7cf",
          "url": "https://github.com/LimeChain/surfpool/commit/7a7c445c4e8b4bcfbeb5e8f56b5a5b84139085f2"
        },
        "date": 1796757512950,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 155.1,
            "range": "149.5..156.7",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 11611.3,
            "range": "11565.1..11757.9",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 2039.1,
            "range": "2020.8..2043.6",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1984.6107564907925,
            "range": "1969.7..1999.6",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2049.7,
            "range": "2040.4..2108.1",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 2003.4609301291057,
            "range": "1990.5..2053.6",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "131298582+michael-moffett@users.noreply.github.com",
            "name": "Michael Moffett",
            "username": "michael-moffett"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "2fca12638b5c25222a74ff290b845d87c90ab32b",
          "message": "fix(core): return -32015 from getTransaction when the datasource reports an unsupported transaction version (#930)",
          "timestamp": "2026-12-09T09:17:13-05:00",
          "tree_id": "a770fccff00ff5eda76958340deedb0496a01106",
          "url": "https://github.com/LimeChain/surfpool/commit/2fca12638b5c25222a74ff290b845d87c90ab32b"
        },
        "date": 1796828554535,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 160.6,
            "range": "157.0..162.7",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 11890.9,
            "range": "11815.1..11917.8",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 2029.8,
            "range": "1976.3..2045.1",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1978.5605820814576,
            "range": "1935.1..1993.9",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2064.7,
            "range": "2043.5..2065.4",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 2010.2924125538923,
            "range": "1990.0..2023.1",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "41898282+github-actions[bot]@users.noreply.github.com",
            "name": "github-actions[bot]",
            "username": "github-actions[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "49dac22bc93f7a52cb855a3d795ab458d73906e5",
          "message": "chore(release): publish v1.10.0 (#990)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-09T15:34:55-05:00",
          "tree_id": "e1f88f6fbd238843ad6b49421be14c4299feecca",
          "url": "https://github.com/LimeChain/surfpool/commit/49dac22bc93f7a52cb855a3d795ab458d73906e5"
        },
        "date": 1796896304894,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 155.2,
            "range": "152.2..160.3",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 15755.7,
            "range": "15304.0..15950.1",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 2405.9,
            "range": "2225.9..2408.9",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 2344.477199173279,
            "range": "2173.8..2348.6",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2398.9,
            "range": "2281.8..2437.7",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 2347.791817945514,
            "range": "2233.9..2374.3",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "134369750+Sathwiksaibogi@users.noreply.github.com",
            "name": "Sathwiksai Bogi",
            "username": "Sathwiksaibogi"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0e9da6fde1d02a93727e947c5f7ec3c7a6ea62c0",
          "message": "fix(rpc): aggregate recent prioritization fees per slot (#944)",
          "timestamp": "2026-12-10T20:57:41-05:00",
          "tree_id": "bc0fbec962c31383bbf87f00e8c19299a75a8a66",
          "url": "https://github.com/LimeChain/surfpool/commit/0e9da6fde1d02a93727e947c5f7ec3c7a6ea62c0"
        },
        "date": 1796981768430,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 156.9,
            "range": "154.1..165.9",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 16816.6,
            "range": "15853.3..17187.3",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 2371.5,
            "range": "2357.9..2493.8",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 2309.16461725548,
            "range": "2307.8..2435.5",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2442.1,
            "range": "2408.7..2459.5",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 2385.3249844278675,
            "range": "2347.9..2399.1",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "micaiahreid@gmail.com",
            "name": "Micaiah Reid",
            "username": "MicaiahReid"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "fad3275c4d8fb5543a2e8147180aee58def6b734",
          "message": "perf(cli): reduce Surfpool startup time to the first TUI frame (#936)",
          "timestamp": "2026-12-11T09:52:29-05:00",
          "tree_id": "ab97de6229b2b4b10bb109b0b7dd02f3d784fdb5",
          "url": "https://github.com/LimeChain/surfpool/commit/fad3275c4d8fb5543a2e8147180aee58def6b734"
        },
        "date": 1797242154151,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 147.8,
            "range": "147.8..154.9",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 11695.6,
            "range": "11601.1..11712.3",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 2027.6,
            "range": "2016.2..2048.2",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1983.2670504980083,
            "range": "1971.4..1997.1",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2079.6,
            "range": "2066.9..2123.5",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 2023.9321783534804,
            "range": "2012.5..2068.4",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "ludo.galabru@solana.org",
            "name": "Ludo Galabru",
            "username": "lgalabru"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "f33355d3259101a65b56c9d9af2c824555a747a2",
          "message": "perf(core): drop a surfnet's snapshot once its accounts are loaded (#1027)",
          "timestamp": "2026-12-15T16:15:39-05:00",
          "tree_id": "ca702e4f1f2cb24171b5b31beb72395740ad3de7",
          "url": "https://github.com/LimeChain/surfpool/commit/f33355d3259101a65b56c9d9af2c824555a747a2"
        },
        "date": 1797409429908,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 159.3,
            "range": "156.3..159.4",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 11857.8,
            "range": "11850.3..12021.1",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 2041.9,
            "range": "2021.6..2047.2",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1987.516495105392,
            "range": "1975.5..1989.2",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2060,
            "range": "2048.9..2083.1",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 2008.4743595702876,
            "range": "1999.0..2037.3",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "102983346+92Infinitus92@users.noreply.github.com",
            "name": "Georgi Petroff",
            "username": "92Infinitus92"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ed9c23f5f6636b8260c85a9be965b292667e088d",
          "message": "feat(scenarios): add the Pyth Core Compatible receiver price feed template (#996)",
          "timestamp": "2026-12-16T14:17:59-05:00",
          "tree_id": "e3d87c2cbef04351c15686b48ecf6314176d7818",
          "url": "https://github.com/LimeChain/surfpool/commit/ed9c23f5f6636b8260c85a9be965b292667e088d"
        },
        "date": 1797452709403,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 124.8,
            "range": "121.2..127.2",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 10912.9,
            "range": "10644.2..11072.6",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1914.7,
            "range": "1911.6..1933.4",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1870.0917357380497,
            "range": "1866.3..1882.8",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 1956.4,
            "range": "1898.0..1969.7",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1910.1235763195764,
            "range": "1858.3..1920.1",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "41898282+github-actions[bot]@users.noreply.github.com",
            "name": "github-actions[bot]",
            "username": "github-actions[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7cadaa7abce71ca258e016d3757d19a7550770b0",
          "message": "chore(release): publish v1.11.0 (#1016)",
          "timestamp": "2026-12-16T16:53:12-05:00",
          "tree_id": "e04e4c66fa80e22ffe0d6b051f3af51e3d3a2586",
          "url": "https://github.com/LimeChain/surfpool/commit/7cadaa7abce71ca258e016d3757d19a7550770b0"
        },
        "date": 1797492693122,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 114.3,
            "range": "113.0..115.2",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 9791.7,
            "range": "9684.8..9866.3",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1766.1,
            "range": "1732.1..1766.8",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1716.4273946582534,
            "range": "1684.5..1720.7",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 1784.4,
            "range": "1784.0..1811.1",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1735.9146769949937,
            "range": "1735.1..1770.4",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "102983346+92Infinitus92@users.noreply.github.com",
            "name": "Georgi Petroff",
            "username": "92Infinitus92"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1db1d50e52c9262b53b38223fb2bb5a3c7190020",
          "message": "fix(scenarios): bundle the latest Pump IDL from pump-public-docs (#1036)",
          "timestamp": "2026-12-17T10:11:14-05:00",
          "tree_id": "34bc32be94617bcddfafec0b2d6717083a404ed7",
          "url": "https://github.com/LimeChain/surfpool/commit/1db1d50e52c9262b53b38223fb2bb5a3c7190020"
        },
        "date": 1797520938783,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 131.7,
            "range": "128.7..132.5",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 11379.4,
            "range": "11181.0..11752.5",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 2015,
            "range": "1974.1..2083.0",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1972.1128829690183,
            "range": "1932.3..2033.4",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2054.7,
            "range": "2050.1..2068.4",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 2011.187935145921,
            "range": "2000.9..2017.1",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "160472666+NikkiAung@users.noreply.github.com",
            "name": "Aung Nanda Oo",
            "username": "NikkiAung"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5064a403991ae1b4ab70ba9755c711c60e15262d",
          "message": "feat(core): name the program error when a transaction fails (#950)\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-18T14:29:04-05:00",
          "tree_id": "6b1c0edbede9399193e69bf6baecfd060edbc910",
          "url": "https://github.com/LimeChain/surfpool/commit/5064a403991ae1b4ab70ba9755c711c60e15262d"
        },
        "date": 1797844840774,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 119.9,
            "range": "113.6..125.2",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 10021.4,
            "range": "9898.8..10566.3",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1834.8,
            "range": "1800.4..1871.0",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1789.327988025633,
            "range": "1755.7..1822.7",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 1875,
            "range": "1837.0..1921.9",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1826.698746485621,
            "range": "1790.2..1875.2",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "155962781+Fahad-Dezloper@users.noreply.github.com",
            "name": "Fahad",
            "username": "Fahad-Dezloper"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2a98876a0af342cdca353909c5e348938f946714",
          "message": "fix(rpc): report the stake minimum delegation as Agave does (#993)",
          "timestamp": "2026-12-22T22:03:45-05:00",
          "tree_id": "63f704474954ce6448fc282d0cb8ceb5106c9e50",
          "url": "https://github.com/LimeChain/surfpool/commit/2a98876a0af342cdca353909c5e348938f946714"
        },
        "date": 1798014925004,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 100,
            "range": "98.0..102.1",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 8274.4,
            "range": "8155.9..8307.5",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1642.8,
            "range": "1567.1..1646.8",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1604.3217319598346,
            "range": "1526.9..1607.8",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 1667.1,
            "range": "1660.6..1681.1",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1623.3029062748517,
            "range": "1616.1..1644.9",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "micaiahreid@gmail.com",
            "name": "Micaiah Reid",
            "username": "MicaiahReid"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "066589896b657cd446cbd75f0c68cedbaad35821",
          "message": "ci: add pull request hygiene checks (#1053)",
          "timestamp": "2026-12-23T09:50:44-05:00",
          "tree_id": "a684eeffeb6b557b0b4e638db60b3dc166f8ebdd",
          "url": "https://github.com/LimeChain/surfpool/commit/066589896b657cd446cbd75f0c68cedbaad35821"
        },
        "date": 1798038308161,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 161,
            "range": "160.8..167.1",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 16927,
            "range": "16332.2..17071.1",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 2401.8,
            "range": "2346.3..2435.4",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 2332.5234836336044,
            "range": "2286.0..2378.2",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2409.9,
            "range": "2305.2..2411.1",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 2348.7592307347627,
            "range": "2245.1..2349.5",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "113476981+aek676@users.noreply.github.com",
            "name": "Anass El Jabiry Kaddir",
            "username": "aek676"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f7e15372746640541dae078feb9ebfd1a7fabec3",
          "message": "fix(core): return processed statuses from getSignatureStatuses (#961)",
          "timestamp": "2026-12-23T09:54:15-05:00",
          "tree_id": "4fe6c474a3f90cdb5b256d53ffb8300ef05116db",
          "url": "https://github.com/LimeChain/surfpool/commit/f7e15372746640541dae078feb9ebfd1a7fabec3"
        },
        "date": 1798039558645,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 169.2,
            "range": "167.2..170.0",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 17494,
            "range": "17452.0..17732.6",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 2400.5,
            "range": "2325.5..2467.1",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 2332.2283785178543,
            "range": "2270.6..2402.6",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2390.6,
            "range": "2325.9..2486.0",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 2328.641005564049,
            "range": "2268.6..2422.0",
            "unit": "tx/s"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "41898282+github-actions[bot]@users.noreply.github.com",
            "name": "github-actions[bot]",
            "username": "github-actions[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "da7dbcd8d5d6106fcac009b4cc1c466785e5ff6b",
          "message": "chore(release): publish v1.12.0 (#1037)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-23T16:30:12-05:00",
          "tree_id": "63ec0268f41fc707814016dae283242fe5a0a9f2",
          "url": "https://github.com/LimeChain/surfpool/commit/da7dbcd8d5d6106fcac009b4cc1c466785e5ff6b"
        },
        "date": 1798536846419,
        "tool": "customBiggerIsBetter",
        "benches": [
          {
            "name": "gpa/rps",
            "value": 135,
            "range": "134.2..137.5",
            "unit": "req/s"
          },
          {
            "name": "reads/rps",
            "value": 11810.3,
            "range": "11694.1..12022.5",
            "unit": "req/s"
          },
          {
            "name": "send_tx_default/send_rate",
            "value": 1992.4,
            "range": "1962.8..2019.8",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_default/tps_confirmed",
            "value": 1946.324691393027,
            "range": "1906.5..1968.6",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/send_rate",
            "value": 2022.7,
            "range": "2017.4..2033.4",
            "unit": "tx/s"
          },
          {
            "name": "send_tx_no_profiling/tps_confirmed",
            "value": 1979.582969690469,
            "range": "1963.0..1979.7",
            "unit": "tx/s"
          }
        ]
      }
    ]
  }
}