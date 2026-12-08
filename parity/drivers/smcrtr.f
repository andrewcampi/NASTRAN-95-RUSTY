      PROGRAM SMCRDR
C     Auto-generated bit-exact parity driver for SMCRTR (Rusty Etch).
      INTEGER CMN_SFACT(2048)
      COMMON /SFACT/ CMN_SFACT
      INTEGER CMN_SMCOMX(2048)
      COMMON /SMCOMX/ CMN_SMCOMX
      INTEGER CMN_SMCOMY(2048)
      COMMON /SMCOMY/ CMN_SMCOMY
      INTEGER CMN_STURMX(2048)
      COMMON /STURMX/ CMN_STURMX
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      INTEGER CMN_ZZZZZZ(2048)
      COMMON /ZZZZZZ/ CMN_ZZZZZZ
      REAL A_ZR(2048)
      DOUBLE PRECISION A_ZD(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_SFACT(IDX_K) = 0
  101 CONTINUE
      CMN_SFACT(1) = 2
      CMN_SFACT(2) = 3
      CMN_SFACT(3) = 4
      CMN_SFACT(4) = 1
      CMN_SFACT(5) = 2
      CMN_SFACT(6) = 3
      CMN_SFACT(7) = 4
      CMN_SFACT(8) = 1
      CMN_SFACT(9) = 2
      CMN_SFACT(10) = 3
      CMN_SFACT(11) = 4
      CMN_SFACT(12) = 1
      CMN_SFACT(13) = 2
      CMN_SFACT(14) = 3
      CMN_SFACT(15) = 4
      CMN_SFACT(16) = 1
      DO 102 IDX_K = 1, 2048
         CMN_SMCOMX(IDX_K) = 0
  102 CONTINUE
      CMN_SMCOMX(1) = 2
      CMN_SMCOMX(2) = 3
      CMN_SMCOMX(3) = 4
      CMN_SMCOMX(4) = 1
      CMN_SMCOMX(5) = 2
      CMN_SMCOMX(6) = 3
      CMN_SMCOMX(7) = 4
      CMN_SMCOMX(8) = 1
      CMN_SMCOMX(9) = 2
      CMN_SMCOMX(10) = 3
      CMN_SMCOMX(11) = 4
      CMN_SMCOMX(12) = 1
      CMN_SMCOMX(13) = 2
      CMN_SMCOMX(14) = 3
      CMN_SMCOMX(15) = 4
      CMN_SMCOMX(16) = 1
      DO 103 IDX_K = 1, 2048
         CMN_SMCOMY(IDX_K) = 0
  103 CONTINUE
      CMN_SMCOMY(1) = 2
      CMN_SMCOMY(2) = 3
      CMN_SMCOMY(3) = 4
      CMN_SMCOMY(4) = 1
      CMN_SMCOMY(5) = 2
      CMN_SMCOMY(6) = 3
      CMN_SMCOMY(7) = 4
      CMN_SMCOMY(8) = 1
      CMN_SMCOMY(9) = 2
      CMN_SMCOMY(10) = 3
      CMN_SMCOMY(11) = 4
      CMN_SMCOMY(12) = 1
      CMN_SMCOMY(13) = 2
      CMN_SMCOMY(14) = 3
      CMN_SMCOMY(15) = 4
      CMN_SMCOMY(16) = 1
      DO 104 IDX_K = 1, 2048
         CMN_STURMX(IDX_K) = 0
  104 CONTINUE
      CMN_STURMX(1) = 2
      CMN_STURMX(2) = 3
      CMN_STURMX(3) = 4
      CMN_STURMX(4) = 1
      CMN_STURMX(5) = 2
      CMN_STURMX(6) = 3
      CMN_STURMX(7) = 4
      CMN_STURMX(8) = 1
      CMN_STURMX(9) = 2
      CMN_STURMX(10) = 3
      CMN_STURMX(11) = 4
      CMN_STURMX(12) = 1
      CMN_STURMX(13) = 2
      CMN_STURMX(14) = 3
      CMN_STURMX(15) = 4
      CMN_STURMX(16) = 1
      DO 105 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  105 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 30030011
      CMN_SYSTEM(47) = 40060022
      CMN_SYSTEM(48) = 50090030
      CMN_SYSTEM(49) = 20120041
      CMN_SYSTEM(50) = 30150002
      CMN_SYSTEM(51) = 40180010
      CMN_SYSTEM(52) = 50210021
      CMN_SYSTEM(53) = 20240032
      CMN_SYSTEM(54) = 30270040
      DO 106 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  106 CONTINUE
      DO 107 IDX_K = 1, 2048
         A_ZR(IDX_K) = 0.0E0
  107 CONTINUE
      A_ZR(1) = -1.500000E0
      A_ZR(2) = -2.750000E0
      A_ZR(3) = -1.750000E0
      A_ZR(4) = 1.500000E0
      A_ZR(5) = -2.000000E0
      A_ZR(6) = 3.250000E0
      A_ZR(7) = -0.250000E0
      A_ZR(8) = 0.750000E0
      A_ZR(9) = -2.250000E0
      A_ZR(10) = -3.250000E0
      A_ZR(11) = -3.500000E0
      A_ZR(12) = 1.500000E0
      A_ZR(13) = -0.500000E0
      A_ZR(14) = 3.750000E0
      A_ZR(15) = 1.750000E0
      A_ZR(16) = -2.000000E0
      A_ZR(17) = -0.500000E0
      A_ZR(18) = -2.500000E0
      A_ZR(19) = 2.250000E0
      A_ZR(20) = -1.000000E0
      A_ZR(21) = -3.750000E0
      A_ZR(22) = -3.000000E0
      A_ZR(23) = -3.750000E0
      A_ZR(24) = 1.500000E0
      A_ZR(25) = -1.500000E0
      A_ZR(26) = 1.250000E0
      A_ZR(27) = -1.250000E0
      A_ZR(28) = 3.750000E0
      A_ZR(29) = -3.750000E0
      A_ZR(30) = -0.250000E0
      A_ZR(31) = 1.750000E0
      A_ZR(32) = 2.250000E0
      DO 108 IDX_K = 1, 2048
         A_ZD(IDX_K) = 0.0D0
  108 CONTINUE
      A_ZD(1) = -0.750000D0
      A_ZD(2) = -3.000000D0
      A_ZD(3) = -3.000000D0
      A_ZD(4) = 2.500000D0
      A_ZD(5) = 0.250000D0
      A_ZD(6) = 3.500000D0
      A_ZD(7) = -2.750000D0
      A_ZD(8) = 3.000000D0
      A_ZD(9) = 3.000000D0
      A_ZD(10) = -3.750000D0
      A_ZD(11) = -1.250000D0
      A_ZD(12) = 1.000000D0
      A_ZD(13) = 2.250000D0
      A_ZD(14) = 0.250000D0
      A_ZD(15) = 0.750000D0
      A_ZD(16) = 3.750000D0
      A_ZD(17) = 1.000000D0
      A_ZD(18) = -3.500000D0
      A_ZD(19) = 0.500000D0
      A_ZD(20) = 3.000000D0
      A_ZD(21) = 1.000000D0
      A_ZD(22) = 0.750000D0
      A_ZD(23) = 0.750000D0
      A_ZD(24) = 0.750000D0
      A_ZD(25) = -2.500000D0
      A_ZD(26) = -3.000000D0
      A_ZD(27) = -0.250000D0
      A_ZD(28) = 2.250000D0
      A_ZD(29) = 2.000000D0
      A_ZD(30) = -3.500000D0
      A_ZD(31) = -2.000000D0
      A_ZD(32) = 2.250000D0
      CALL SMCRTR(A_ZR, A_ZD)
      WRITE (6, 900) 1
      DO 109 IDX_K = 1, 2048
         IF (A_ZR(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'ZR', IDX_K, A_ZR(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (A_ZD(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'ZD', IDX_K, A_ZD(IDX_K)
         END IF
  110 CONTINUE
      DO 111 IDX_K = 1, 2048
         IF (CMN_SFACT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SFACT', IDX_K, CMN_SFACT(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (CMN_SMCOMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMX', IDX_K, CMN_SMCOMX(IDX_K)
         END IF
  112 CONTINUE
      DO 113 IDX_K = 1, 2048
         IF (CMN_SMCOMY(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMY', IDX_K, CMN_SMCOMY(IDX_K)
         END IF
  113 CONTINUE
      DO 114 IDX_K = 1, 2048
         IF (CMN_STURMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STURMX', IDX_K, CMN_STURMX(IDX_K)
         END IF
  114 CONTINUE
      DO 115 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  115 CONTINUE
      DO 116 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  116 CONTINUE
C     ---- CASE 2 ----
      DO 117 IDX_K = 1, 2048
         CMN_SFACT(IDX_K) = 0
  117 CONTINUE
      CMN_SFACT(1) = 1
      CMN_SFACT(2) = 2
      CMN_SFACT(3) = 3
      CMN_SFACT(4) = 4
      CMN_SFACT(5) = 1
      CMN_SFACT(6) = 2
      CMN_SFACT(7) = 3
      CMN_SFACT(8) = 4
      CMN_SFACT(9) = 1
      CMN_SFACT(10) = 2
      CMN_SFACT(11) = 3
      CMN_SFACT(12) = 4
      CMN_SFACT(13) = 1
      CMN_SFACT(14) = 2
      CMN_SFACT(15) = 3
      CMN_SFACT(16) = 4
      DO 118 IDX_K = 1, 2048
         CMN_SMCOMX(IDX_K) = 0
  118 CONTINUE
      CMN_SMCOMX(1) = 1
      CMN_SMCOMX(2) = 2
      CMN_SMCOMX(3) = 3
      CMN_SMCOMX(4) = 4
      CMN_SMCOMX(5) = 1
      CMN_SMCOMX(6) = 2
      CMN_SMCOMX(7) = 3
      CMN_SMCOMX(8) = 4
      CMN_SMCOMX(9) = 1
      CMN_SMCOMX(10) = 2
      CMN_SMCOMX(11) = 3
      CMN_SMCOMX(12) = 4
      CMN_SMCOMX(13) = 1
      CMN_SMCOMX(14) = 2
      CMN_SMCOMX(15) = 3
      CMN_SMCOMX(16) = 4
      DO 119 IDX_K = 1, 2048
         CMN_SMCOMY(IDX_K) = 0
  119 CONTINUE
      CMN_SMCOMY(1) = 1
      CMN_SMCOMY(2) = 2
      CMN_SMCOMY(3) = 3
      CMN_SMCOMY(4) = 4
      CMN_SMCOMY(5) = 1
      CMN_SMCOMY(6) = 2
      CMN_SMCOMY(7) = 3
      CMN_SMCOMY(8) = 4
      CMN_SMCOMY(9) = 1
      CMN_SMCOMY(10) = 2
      CMN_SMCOMY(11) = 3
      CMN_SMCOMY(12) = 4
      CMN_SMCOMY(13) = 1
      CMN_SMCOMY(14) = 2
      CMN_SMCOMY(15) = 3
      CMN_SMCOMY(16) = 4
      DO 120 IDX_K = 1, 2048
         CMN_STURMX(IDX_K) = 0
  120 CONTINUE
      CMN_STURMX(1) = 1
      CMN_STURMX(2) = 2
      CMN_STURMX(3) = 3
      CMN_STURMX(4) = 4
      CMN_STURMX(5) = 1
      CMN_STURMX(6) = 2
      CMN_STURMX(7) = 3
      CMN_STURMX(8) = 4
      CMN_STURMX(9) = 1
      CMN_STURMX(10) = 2
      CMN_STURMX(11) = 3
      CMN_STURMX(12) = 4
      CMN_STURMX(13) = 1
      CMN_STURMX(14) = 2
      CMN_STURMX(15) = 3
      CMN_STURMX(16) = 4
      DO 121 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  121 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 40030021
      CMN_SYSTEM(47) = 50060032
      CMN_SYSTEM(48) = 20090040
      CMN_SYSTEM(49) = 30120001
      CMN_SYSTEM(50) = 40150012
      CMN_SYSTEM(51) = 50180020
      CMN_SYSTEM(52) = 20210031
      CMN_SYSTEM(53) = 30240042
      CMN_SYSTEM(54) = 40270000
      DO 122 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  122 CONTINUE
      DO 123 IDX_K = 1, 2048
         A_ZR(IDX_K) = 0.0E0
  123 CONTINUE
      A_ZR(1) = 0.000000E0
      A_ZR(2) = 0.000000E0
      A_ZR(3) = 0.000000E0
      A_ZR(4) = 1.000000E0
      A_ZR(5) = 0.250000E0
      A_ZR(6) = 0.750000E0
      A_ZR(7) = 3.000000E0
      A_ZR(8) = -1.750000E0
      A_ZR(9) = 1.250000E0
      A_ZR(10) = -3.000000E0
      A_ZR(11) = 1.750000E0
      A_ZR(12) = 2.250000E0
      A_ZR(13) = 1.000000E0
      A_ZR(14) = 1.250000E0
      A_ZR(15) = 0.500000E0
      A_ZR(16) = -2.000000E0
      A_ZR(17) = 0.750000E0
      A_ZR(18) = 0.750000E0
      A_ZR(19) = -0.750000E0
      A_ZR(20) = -3.750000E0
      A_ZR(21) = 2.750000E0
      A_ZR(22) = -1.750000E0
      A_ZR(23) = -2.500000E0
      A_ZR(24) = -2.000000E0
      A_ZR(25) = 1.000000E0
      A_ZR(26) = -2.750000E0
      A_ZR(27) = 1.750000E0
      A_ZR(28) = -1.500000E0
      A_ZR(29) = 1.000000E0
      A_ZR(30) = 1.750000E0
      A_ZR(31) = 0.000000E0
      A_ZR(32) = -0.500000E0
      DO 124 IDX_K = 1, 2048
         A_ZD(IDX_K) = 0.0D0
  124 CONTINUE
      A_ZD(1) = 0.000000D0
      A_ZD(2) = 0.000000D0
      A_ZD(3) = 0.000000D0
      A_ZD(4) = 0.250000D0
      A_ZD(5) = 1.750000D0
      A_ZD(6) = -2.250000D0
      A_ZD(7) = -0.500000D0
      A_ZD(8) = -3.500000D0
      A_ZD(9) = 1.250000D0
      A_ZD(10) = -1.000000D0
      A_ZD(11) = 1.500000D0
      A_ZD(12) = 2.500000D0
      A_ZD(13) = -3.250000D0
      A_ZD(14) = 0.750000D0
      A_ZD(15) = 3.750000D0
      A_ZD(16) = 2.000000D0
      A_ZD(17) = 0.250000D0
      A_ZD(18) = 0.250000D0
      A_ZD(19) = -1.000000D0
      A_ZD(20) = -3.250000D0
      A_ZD(21) = 1.250000D0
      A_ZD(22) = 0.250000D0
      A_ZD(23) = 1.750000D0
      A_ZD(24) = 0.500000D0
      A_ZD(25) = 3.000000D0
      A_ZD(26) = -3.250000D0
      A_ZD(27) = -1.000000D0
      A_ZD(28) = -3.000000D0
      A_ZD(29) = -0.750000D0
      A_ZD(30) = -2.000000D0
      A_ZD(31) = 1.250000D0
      A_ZD(32) = 0.250000D0
      CALL SMCRTR(A_ZR, A_ZD)
      WRITE (6, 900) 2
      DO 125 IDX_K = 1, 2048
         IF (A_ZR(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'ZR', IDX_K, A_ZR(IDX_K)
         END IF
  125 CONTINUE
      DO 126 IDX_K = 1, 2048
         IF (A_ZD(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'ZD', IDX_K, A_ZD(IDX_K)
         END IF
  126 CONTINUE
      DO 127 IDX_K = 1, 2048
         IF (CMN_SFACT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SFACT', IDX_K, CMN_SFACT(IDX_K)
         END IF
  127 CONTINUE
      DO 128 IDX_K = 1, 2048
         IF (CMN_SMCOMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMX', IDX_K, CMN_SMCOMX(IDX_K)
         END IF
  128 CONTINUE
      DO 129 IDX_K = 1, 2048
         IF (CMN_SMCOMY(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMY', IDX_K, CMN_SMCOMY(IDX_K)
         END IF
  129 CONTINUE
      DO 130 IDX_K = 1, 2048
         IF (CMN_STURMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STURMX', IDX_K, CMN_STURMX(IDX_K)
         END IF
  130 CONTINUE
      DO 131 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  131 CONTINUE
      DO 132 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  132 CONTINUE
C     ---- CASE 3 ----
      DO 133 IDX_K = 1, 2048
         CMN_SFACT(IDX_K) = 0
  133 CONTINUE
      CMN_SFACT(1) = 4
      CMN_SFACT(2) = 1
      CMN_SFACT(3) = 2
      CMN_SFACT(4) = 3
      CMN_SFACT(5) = 4
      CMN_SFACT(6) = 1
      CMN_SFACT(7) = 2
      CMN_SFACT(8) = 3
      CMN_SFACT(9) = 4
      CMN_SFACT(10) = 1
      CMN_SFACT(11) = 2
      CMN_SFACT(12) = 3
      CMN_SFACT(13) = 4
      CMN_SFACT(14) = 1
      CMN_SFACT(15) = 2
      CMN_SFACT(16) = 3
      DO 134 IDX_K = 1, 2048
         CMN_SMCOMX(IDX_K) = 0
  134 CONTINUE
      CMN_SMCOMX(1) = 4
      CMN_SMCOMX(2) = 1
      CMN_SMCOMX(3) = 2
      CMN_SMCOMX(4) = 3
      CMN_SMCOMX(5) = 4
      CMN_SMCOMX(6) = 1
      CMN_SMCOMX(7) = 2
      CMN_SMCOMX(8) = 3
      CMN_SMCOMX(9) = 4
      CMN_SMCOMX(10) = 1
      CMN_SMCOMX(11) = 2
      CMN_SMCOMX(12) = 3
      CMN_SMCOMX(13) = 4
      CMN_SMCOMX(14) = 1
      CMN_SMCOMX(15) = 2
      CMN_SMCOMX(16) = 3
      DO 135 IDX_K = 1, 2048
         CMN_SMCOMY(IDX_K) = 0
  135 CONTINUE
      CMN_SMCOMY(1) = 4
      CMN_SMCOMY(2) = 1
      CMN_SMCOMY(3) = 2
      CMN_SMCOMY(4) = 3
      CMN_SMCOMY(5) = 4
      CMN_SMCOMY(6) = 1
      CMN_SMCOMY(7) = 2
      CMN_SMCOMY(8) = 3
      CMN_SMCOMY(9) = 4
      CMN_SMCOMY(10) = 1
      CMN_SMCOMY(11) = 2
      CMN_SMCOMY(12) = 3
      CMN_SMCOMY(13) = 4
      CMN_SMCOMY(14) = 1
      CMN_SMCOMY(15) = 2
      CMN_SMCOMY(16) = 3
      DO 136 IDX_K = 1, 2048
         CMN_STURMX(IDX_K) = 0
  136 CONTINUE
      CMN_STURMX(1) = 4
      CMN_STURMX(2) = 1
      CMN_STURMX(3) = 2
      CMN_STURMX(4) = 3
      CMN_STURMX(5) = 4
      CMN_STURMX(6) = 1
      CMN_STURMX(7) = 2
      CMN_STURMX(8) = 3
      CMN_STURMX(9) = 4
      CMN_STURMX(10) = 1
      CMN_STURMX(11) = 2
      CMN_STURMX(12) = 3
      CMN_STURMX(13) = 4
      CMN_STURMX(14) = 1
      CMN_STURMX(15) = 2
      CMN_STURMX(16) = 3
      DO 137 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  137 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 50030031
      CMN_SYSTEM(47) = 20060042
      CMN_SYSTEM(48) = 30090000
      CMN_SYSTEM(49) = 40120011
      CMN_SYSTEM(50) = 50150022
      CMN_SYSTEM(51) = 20180030
      CMN_SYSTEM(52) = 30210041
      CMN_SYSTEM(53) = 40240002
      CMN_SYSTEM(54) = 50270010
      DO 138 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  138 CONTINUE
      DO 139 IDX_K = 1, 2048
         A_ZR(IDX_K) = 0.0E0
  139 CONTINUE
      A_ZR(1) = 3.250000E0
      A_ZR(2) = 2.250000E0
      A_ZR(3) = -0.750000E0
      A_ZR(4) = 3.000000E0
      A_ZR(5) = 3.750000E0
      A_ZR(6) = -1.500000E0
      A_ZR(7) = -3.750000E0
      A_ZR(8) = 1.250000E0
      A_ZR(9) = 1.500000E0
      A_ZR(10) = 1.000000E0
      A_ZR(11) = -3.000000E0
      A_ZR(12) = 3.500000E0
      A_ZR(13) = -1.250000E0
      A_ZR(14) = -3.250000E0
      A_ZR(15) = -1.000000E0
      A_ZR(16) = 0.250000E0
      A_ZR(17) = -3.250000E0
      A_ZR(18) = 2.000000E0
      A_ZR(19) = 2.000000E0
      A_ZR(20) = 1.500000E0
      A_ZR(21) = -2.000000E0
      A_ZR(22) = -2.250000E0
      A_ZR(23) = 0.250000E0
      A_ZR(24) = -2.250000E0
      A_ZR(25) = -0.250000E0
      A_ZR(26) = 3.250000E0
      A_ZR(27) = 1.750000E0
      A_ZR(28) = -3.500000E0
      A_ZR(29) = 0.750000E0
      A_ZR(30) = -3.250000E0
      A_ZR(31) = 3.250000E0
      A_ZR(32) = 1.250000E0
      DO 140 IDX_K = 1, 2048
         A_ZD(IDX_K) = 0.0D0
  140 CONTINUE
      A_ZD(1) = 1.750000D0
      A_ZD(2) = 1.500000D0
      A_ZD(3) = 3.750000D0
      A_ZD(4) = 0.750000D0
      A_ZD(5) = 3.500000D0
      A_ZD(6) = -0.250000D0
      A_ZD(7) = -1.250000D0
      A_ZD(8) = 1.000000D0
      A_ZD(9) = 3.750000D0
      A_ZD(10) = -1.000000D0
      A_ZD(11) = 2.250000D0
      A_ZD(12) = 0.750000D0
      A_ZD(13) = 3.000000D0
      A_ZD(14) = -1.250000D0
      A_ZD(15) = 0.750000D0
      A_ZD(16) = -0.750000D0
      A_ZD(17) = -3.250000D0
      A_ZD(18) = -2.250000D0
      A_ZD(19) = 0.500000D0
      A_ZD(20) = -1.500000D0
      A_ZD(21) = 3.000000D0
      A_ZD(22) = -1.250000D0
      A_ZD(23) = 3.250000D0
      A_ZD(24) = 3.250000D0
      A_ZD(25) = -3.000000D0
      A_ZD(26) = 1.500000D0
      A_ZD(27) = 3.750000D0
      A_ZD(28) = 2.000000D0
      A_ZD(29) = -3.500000D0
      A_ZD(30) = 3.000000D0
      A_ZD(31) = 1.000000D0
      A_ZD(32) = 1.750000D0
      CALL SMCRTR(A_ZR, A_ZD)
      WRITE (6, 900) 3
      DO 141 IDX_K = 1, 2048
         IF (A_ZR(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'ZR', IDX_K, A_ZR(IDX_K)
         END IF
  141 CONTINUE
      DO 142 IDX_K = 1, 2048
         IF (A_ZD(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'ZD', IDX_K, A_ZD(IDX_K)
         END IF
  142 CONTINUE
      DO 143 IDX_K = 1, 2048
         IF (CMN_SFACT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SFACT', IDX_K, CMN_SFACT(IDX_K)
         END IF
  143 CONTINUE
      DO 144 IDX_K = 1, 2048
         IF (CMN_SMCOMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMX', IDX_K, CMN_SMCOMX(IDX_K)
         END IF
  144 CONTINUE
      DO 145 IDX_K = 1, 2048
         IF (CMN_SMCOMY(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SMCOMY', IDX_K, CMN_SMCOMY(IDX_K)
         END IF
  145 CONTINUE
      DO 146 IDX_K = 1, 2048
         IF (CMN_STURMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STURMX', IDX_K, CMN_STURMX(IDX_K)
         END IF
  146 CONTINUE
      DO 147 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  147 CONTINUE
      DO 148 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  148 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
