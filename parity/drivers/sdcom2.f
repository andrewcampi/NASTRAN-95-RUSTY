      PROGRAM SDCODR
C     Auto-generated bit-exact parity driver for SDCOM2 (Rusty Etch).
      INTEGER CMN_SDCOMX(2048)
      COMMON /SDCOMX/ CMN_SDCOMX
      DOUBLE PRECISION A_P(2048)
      INTEGER A_AC(2048)
      DOUBLE PRECISION A_WA(2048)
      DOUBLE PRECISION A_WB(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_SDCOMX(IDX_K) = 0
  101 CONTINUE
      CMN_SDCOMX(1) = 2
      CMN_SDCOMX(2) = 3
      CMN_SDCOMX(3) = 4
      CMN_SDCOMX(4) = 1
      CMN_SDCOMX(5) = 2
      CMN_SDCOMX(6) = 3
      CMN_SDCOMX(7) = 4
      CMN_SDCOMX(8) = 1
      CMN_SDCOMX(9) = 2
      CMN_SDCOMX(10) = 3
      CMN_SDCOMX(11) = 4
      CMN_SDCOMX(12) = 1
      CMN_SDCOMX(13) = 2
      CMN_SDCOMX(14) = 3
      CMN_SDCOMX(15) = 4
      CMN_SDCOMX(16) = 1
      DO 102 IDX_K = 1, 2048
         A_P(IDX_K) = 0.0D0
  102 CONTINUE
      A_P(1) = 0.750000D0
      A_P(2) = 1.000000D0
      A_P(3) = -2.000000D0
      A_P(4) = 3.250000D0
      A_P(5) = 3.000000D0
      A_P(6) = 2.750000D0
      A_P(7) = -1.000000D0
      A_P(8) = 1.500000D0
      A_P(9) = 3.750000D0
      A_P(10) = -2.750000D0
      A_P(11) = -2.750000D0
      A_P(12) = 2.000000D0
      A_P(13) = -0.250000D0
      A_P(14) = 0.500000D0
      A_P(15) = -1.500000D0
      A_P(16) = -2.500000D0
      A_P(17) = -3.750000D0
      A_P(18) = 0.250000D0
      A_P(19) = -2.000000D0
      A_P(20) = -0.500000D0
      A_P(21) = 0.500000D0
      A_P(22) = -0.750000D0
      A_P(23) = -3.000000D0
      A_P(24) = -3.000000D0
      A_P(25) = -2.250000D0
      A_P(26) = -1.000000D0
      A_P(27) = 2.250000D0
      A_P(28) = 0.750000D0
      A_P(29) = 1.750000D0
      A_P(30) = 1.750000D0
      A_P(31) = 1.000000D0
      A_P(32) = 0.250000D0
      DO 103 IDX_K = 1, 2048
         A_AC(IDX_K) = 0
  103 CONTINUE
      A_AC(1) = 1
      A_AC(2) = 2
      A_AC(3) = 3
      A_AC(4) = 4
      A_AC(5) = 1
      A_AC(6) = 2
      A_AC(7) = 3
      A_AC(8) = 4
      A_AC(9) = 1
      A_AC(10) = 2
      A_AC(11) = 3
      A_AC(12) = 4
      A_AC(13) = 1
      A_AC(14) = 2
      A_AC(15) = 3
      A_AC(16) = 4
      A_AC(17) = 1
      A_AC(18) = 2
      A_AC(19) = 3
      A_AC(20) = 4
      A_AC(21) = 1
      A_AC(22) = 2
      A_AC(23) = 3
      A_AC(24) = 4
      A_AC(25) = 1
      A_AC(26) = 2
      A_AC(27) = 3
      A_AC(28) = 4
      A_AC(29) = 1
      A_AC(30) = 2
      A_AC(31) = 3
      A_AC(32) = 4
      DO 104 IDX_K = 1, 2048
         A_WA(IDX_K) = 0.0D0
  104 CONTINUE
      A_WA(1) = 0.500000D0
      A_WA(2) = 0.750000D0
      A_WA(3) = -2.750000D0
      A_WA(4) = -0.750000D0
      A_WA(5) = 0.500000D0
      A_WA(6) = -2.750000D0
      A_WA(7) = -2.750000D0
      A_WA(8) = 0.250000D0
      A_WA(9) = 3.250000D0
      A_WA(10) = -1.000000D0
      A_WA(11) = 1.500000D0
      A_WA(12) = 0.250000D0
      A_WA(13) = 0.250000D0
      A_WA(14) = -3.000000D0
      A_WA(15) = -2.250000D0
      A_WA(16) = 1.000000D0
      A_WA(17) = 3.500000D0
      A_WA(18) = 1.500000D0
      A_WA(19) = -2.750000D0
      A_WA(20) = 3.000000D0
      A_WA(21) = 3.000000D0
      A_WA(22) = 2.500000D0
      A_WA(23) = -1.500000D0
      A_WA(24) = -1.250000D0
      A_WA(25) = -1.000000D0
      A_WA(26) = -0.500000D0
      A_WA(27) = -3.250000D0
      A_WA(28) = 2.000000D0
      A_WA(29) = 0.750000D0
      A_WA(30) = -1.000000D0
      A_WA(31) = -0.750000D0
      A_WA(32) = -2.000000D0
      DO 105 IDX_K = 1, 2048
         A_WB(IDX_K) = 0.0D0
  105 CONTINUE
      A_WB(1) = -1.500000D0
      A_WB(2) = 3.500000D0
      A_WB(3) = 1.750000D0
      A_WB(4) = -2.500000D0
      A_WB(5) = 3.000000D0
      A_WB(6) = -1.250000D0
      A_WB(7) = -0.500000D0
      A_WB(8) = 2.750000D0
      A_WB(9) = -3.750000D0
      A_WB(10) = 2.250000D0
      A_WB(11) = 2.750000D0
      A_WB(12) = 2.750000D0
      A_WB(13) = -2.000000D0
      A_WB(14) = 0.750000D0
      A_WB(15) = -0.250000D0
      A_WB(16) = -3.000000D0
      A_WB(17) = 0.500000D0
      A_WB(18) = 1.000000D0
      A_WB(19) = 2.750000D0
      A_WB(20) = -1.250000D0
      A_WB(21) = -3.500000D0
      A_WB(22) = -1.250000D0
      A_WB(23) = 0.750000D0
      A_WB(24) = 2.250000D0
      A_WB(25) = 1.000000D0
      A_WB(26) = -0.250000D0
      A_WB(27) = 0.500000D0
      A_WB(28) = -0.250000D0
      A_WB(29) = 0.750000D0
      A_WB(30) = -2.750000D0
      A_WB(31) = 0.250000D0
      A_WB(32) = 1.250000D0
      CALL SDCOM2(A_P, A_AC, A_WA, A_WB)
      WRITE (6, 900) 1
      DO 106 IDX_K = 1, 2048
         IF (A_P(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'P', IDX_K, A_P(IDX_K)
         END IF
  106 CONTINUE
      DO 107 IDX_K = 1, 2048
         IF (A_WB(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'WB', IDX_K, A_WB(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_SDCOMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SDCOMX', IDX_K, CMN_SDCOMX(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 2 ----
      DO 109 IDX_K = 1, 2048
         CMN_SDCOMX(IDX_K) = 0
  109 CONTINUE
      CMN_SDCOMX(1) = 1
      CMN_SDCOMX(2) = 2
      CMN_SDCOMX(3) = 3
      CMN_SDCOMX(4) = 4
      CMN_SDCOMX(5) = 1
      CMN_SDCOMX(6) = 2
      CMN_SDCOMX(7) = 3
      CMN_SDCOMX(8) = 4
      CMN_SDCOMX(9) = 1
      CMN_SDCOMX(10) = 2
      CMN_SDCOMX(11) = 3
      CMN_SDCOMX(12) = 4
      CMN_SDCOMX(13) = 1
      CMN_SDCOMX(14) = 2
      CMN_SDCOMX(15) = 3
      CMN_SDCOMX(16) = 4
      DO 110 IDX_K = 1, 2048
         A_P(IDX_K) = 0.0D0
  110 CONTINUE
      A_P(1) = -3.250000D0
      A_P(2) = 1.500000D0
      A_P(3) = -0.750000D0
      A_P(4) = 3.500000D0
      A_P(5) = 0.500000D0
      A_P(6) = -3.500000D0
      A_P(7) = 3.000000D0
      A_P(8) = -0.750000D0
      A_P(9) = 3.750000D0
      A_P(10) = -3.000000D0
      A_P(11) = 2.250000D0
      A_P(12) = 2.500000D0
      A_P(13) = -2.500000D0
      A_P(14) = -0.500000D0
      A_P(15) = -0.750000D0
      A_P(16) = -1.000000D0
      A_P(17) = -2.000000D0
      A_P(18) = 3.250000D0
      A_P(19) = 0.500000D0
      A_P(20) = -3.000000D0
      A_P(21) = -2.000000D0
      A_P(22) = 1.750000D0
      A_P(23) = -3.500000D0
      A_P(24) = 3.750000D0
      A_P(25) = -0.250000D0
      A_P(26) = 2.750000D0
      A_P(27) = -3.500000D0
      A_P(28) = 0.750000D0
      A_P(29) = -0.750000D0
      A_P(30) = 0.500000D0
      A_P(31) = -3.000000D0
      A_P(32) = 3.250000D0
      DO 111 IDX_K = 1, 2048
         A_AC(IDX_K) = 0
  111 CONTINUE
      A_AC(1) = 4
      A_AC(2) = 1
      A_AC(3) = 2
      A_AC(4) = 3
      A_AC(5) = 4
      A_AC(6) = 1
      A_AC(7) = 2
      A_AC(8) = 3
      A_AC(9) = 4
      A_AC(10) = 1
      A_AC(11) = 2
      A_AC(12) = 3
      A_AC(13) = 4
      A_AC(14) = 1
      A_AC(15) = 2
      A_AC(16) = 3
      A_AC(17) = 4
      A_AC(18) = 1
      A_AC(19) = 2
      A_AC(20) = 3
      A_AC(21) = 4
      A_AC(22) = 1
      A_AC(23) = 2
      A_AC(24) = 3
      A_AC(25) = 4
      A_AC(26) = 1
      A_AC(27) = 2
      A_AC(28) = 3
      A_AC(29) = 4
      A_AC(30) = 1
      A_AC(31) = 2
      A_AC(32) = 3
      DO 112 IDX_K = 1, 2048
         A_WA(IDX_K) = 0.0D0
  112 CONTINUE
      A_WA(1) = -1.500000D0
      A_WA(2) = 0.750000D0
      A_WA(3) = -0.250000D0
      A_WA(4) = -0.500000D0
      A_WA(5) = 1.000000D0
      A_WA(6) = -2.000000D0
      A_WA(7) = 0.750000D0
      A_WA(8) = -3.500000D0
      A_WA(9) = -1.500000D0
      A_WA(10) = 1.500000D0
      A_WA(11) = -0.750000D0
      A_WA(12) = -1.750000D0
      A_WA(13) = 0.500000D0
      A_WA(14) = 3.000000D0
      A_WA(15) = 2.250000D0
      A_WA(16) = -1.250000D0
      A_WA(17) = 3.500000D0
      A_WA(18) = -3.000000D0
      A_WA(19) = 2.750000D0
      A_WA(20) = -0.750000D0
      A_WA(21) = -3.750000D0
      A_WA(22) = -1.000000D0
      A_WA(23) = -3.000000D0
      A_WA(24) = -2.250000D0
      A_WA(25) = 3.250000D0
      A_WA(26) = -1.500000D0
      A_WA(27) = 3.000000D0
      A_WA(28) = 3.750000D0
      A_WA(29) = 0.750000D0
      A_WA(30) = -1.250000D0
      A_WA(31) = 2.500000D0
      A_WA(32) = 3.250000D0
      DO 113 IDX_K = 1, 2048
         A_WB(IDX_K) = 0.0D0
  113 CONTINUE
      A_WB(1) = -2.750000D0
      A_WB(2) = -1.750000D0
      A_WB(3) = 3.500000D0
      A_WB(4) = -2.000000D0
      A_WB(5) = -3.750000D0
      A_WB(6) = 3.750000D0
      A_WB(7) = 0.750000D0
      A_WB(8) = 0.750000D0
      A_WB(9) = 1.250000D0
      A_WB(10) = -3.000000D0
      A_WB(11) = 1.000000D0
      A_WB(12) = 2.500000D0
      A_WB(13) = -3.250000D0
      A_WB(14) = -0.500000D0
      A_WB(15) = -0.500000D0
      A_WB(16) = -1.750000D0
      A_WB(17) = 1.500000D0
      A_WB(18) = -1.750000D0
      A_WB(19) = 3.000000D0
      A_WB(20) = 2.000000D0
      A_WB(21) = -3.750000D0
      A_WB(22) = 1.750000D0
      A_WB(23) = 0.250000D0
      A_WB(24) = 2.500000D0
      A_WB(25) = 0.750000D0
      A_WB(26) = -2.500000D0
      A_WB(27) = -1.750000D0
      A_WB(28) = -2.250000D0
      A_WB(29) = -2.000000D0
      A_WB(30) = -2.750000D0
      A_WB(31) = 3.000000D0
      A_WB(32) = 0.250000D0
      CALL SDCOM2(A_P, A_AC, A_WA, A_WB)
      WRITE (6, 900) 2
      DO 114 IDX_K = 1, 2048
         IF (A_P(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'P', IDX_K, A_P(IDX_K)
         END IF
  114 CONTINUE
      DO 115 IDX_K = 1, 2048
         IF (A_WB(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'WB', IDX_K, A_WB(IDX_K)
         END IF
  115 CONTINUE
      DO 116 IDX_K = 1, 2048
         IF (CMN_SDCOMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SDCOMX', IDX_K, CMN_SDCOMX(IDX_K)
         END IF
  116 CONTINUE
C     ---- CASE 3 ----
      DO 117 IDX_K = 1, 2048
         CMN_SDCOMX(IDX_K) = 0
  117 CONTINUE
      CMN_SDCOMX(1) = 4
      CMN_SDCOMX(2) = 1
      CMN_SDCOMX(3) = 2
      CMN_SDCOMX(4) = 3
      CMN_SDCOMX(5) = 4
      CMN_SDCOMX(6) = 1
      CMN_SDCOMX(7) = 2
      CMN_SDCOMX(8) = 3
      CMN_SDCOMX(9) = 4
      CMN_SDCOMX(10) = 1
      CMN_SDCOMX(11) = 2
      CMN_SDCOMX(12) = 3
      CMN_SDCOMX(13) = 4
      CMN_SDCOMX(14) = 1
      CMN_SDCOMX(15) = 2
      CMN_SDCOMX(16) = 3
      DO 118 IDX_K = 1, 2048
         A_P(IDX_K) = 0.0D0
  118 CONTINUE
      A_P(1) = 1.750000D0
      A_P(2) = -3.500000D0
      A_P(3) = -1.750000D0
      A_P(4) = -0.500000D0
      A_P(5) = 0.750000D0
      A_P(6) = -3.250000D0
      A_P(7) = 3.500000D0
      A_P(8) = -0.500000D0
      A_P(9) = 0.750000D0
      A_P(10) = -2.500000D0
      A_P(11) = -3.750000D0
      A_P(12) = -1.250000D0
      A_P(13) = -0.500000D0
      A_P(14) = 1.750000D0
      A_P(15) = -3.750000D0
      A_P(16) = 0.500000D0
      A_P(17) = 3.000000D0
      A_P(18) = 0.500000D0
      A_P(19) = 2.500000D0
      A_P(20) = 0.750000D0
      A_P(21) = 2.250000D0
      A_P(22) = -0.250000D0
      A_P(23) = 1.750000D0
      A_P(24) = 3.000000D0
      A_P(25) = 3.250000D0
      A_P(26) = -3.500000D0
      A_P(27) = 0.750000D0
      A_P(28) = -1.750000D0
      A_P(29) = 0.750000D0
      A_P(30) = -0.250000D0
      A_P(31) = 0.750000D0
      A_P(32) = -1.500000D0
      DO 119 IDX_K = 1, 2048
         A_AC(IDX_K) = 0
  119 CONTINUE
      A_AC(1) = 3
      A_AC(2) = 4
      A_AC(3) = 1
      A_AC(4) = 2
      A_AC(5) = 3
      A_AC(6) = 4
      A_AC(7) = 1
      A_AC(8) = 2
      A_AC(9) = 3
      A_AC(10) = 4
      A_AC(11) = 1
      A_AC(12) = 2
      A_AC(13) = 3
      A_AC(14) = 4
      A_AC(15) = 1
      A_AC(16) = 2
      A_AC(17) = 3
      A_AC(18) = 4
      A_AC(19) = 1
      A_AC(20) = 2
      A_AC(21) = 3
      A_AC(22) = 4
      A_AC(23) = 1
      A_AC(24) = 2
      A_AC(25) = 3
      A_AC(26) = 4
      A_AC(27) = 1
      A_AC(28) = 2
      A_AC(29) = 3
      A_AC(30) = 4
      A_AC(31) = 1
      A_AC(32) = 2
      DO 120 IDX_K = 1, 2048
         A_WA(IDX_K) = 0.0D0
  120 CONTINUE
      A_WA(1) = -3.000000D0
      A_WA(2) = -3.250000D0
      A_WA(3) = 0.750000D0
      A_WA(4) = -3.750000D0
      A_WA(5) = 1.750000D0
      A_WA(6) = 3.750000D0
      A_WA(7) = 3.000000D0
      A_WA(8) = -0.750000D0
      A_WA(9) = -2.250000D0
      A_WA(10) = -3.750000D0
      A_WA(11) = -2.500000D0
      A_WA(12) = -3.500000D0
      A_WA(13) = -3.500000D0
      A_WA(14) = -2.500000D0
      A_WA(15) = 0.250000D0
      A_WA(16) = -3.000000D0
      A_WA(17) = -3.750000D0
      A_WA(18) = 3.250000D0
      A_WA(19) = -2.000000D0
      A_WA(20) = 2.000000D0
      A_WA(21) = 0.250000D0
      A_WA(22) = -1.500000D0
      A_WA(23) = 0.750000D0
      A_WA(24) = -0.750000D0
      A_WA(25) = 3.500000D0
      A_WA(26) = -1.000000D0
      A_WA(27) = -3.500000D0
      A_WA(28) = -0.750000D0
      A_WA(29) = 2.000000D0
      A_WA(30) = 0.500000D0
      A_WA(31) = 0.500000D0
      A_WA(32) = -3.750000D0
      DO 121 IDX_K = 1, 2048
         A_WB(IDX_K) = 0.0D0
  121 CONTINUE
      A_WB(1) = 1.500000D0
      A_WB(2) = 0.250000D0
      A_WB(3) = -2.250000D0
      A_WB(4) = 3.500000D0
      A_WB(5) = 1.250000D0
      A_WB(6) = 2.500000D0
      A_WB(7) = -1.750000D0
      A_WB(8) = 2.500000D0
      A_WB(9) = 2.000000D0
      A_WB(10) = 1.250000D0
      A_WB(11) = -3.000000D0
      A_WB(12) = 3.000000D0
      A_WB(13) = -1.000000D0
      A_WB(14) = 2.250000D0
      A_WB(15) = 1.000000D0
      A_WB(16) = -2.000000D0
      A_WB(17) = 1.250000D0
      A_WB(18) = -0.500000D0
      A_WB(19) = 3.750000D0
      A_WB(20) = 1.500000D0
      A_WB(21) = 2.250000D0
      A_WB(22) = 0.750000D0
      A_WB(23) = 1.000000D0
      A_WB(24) = -0.500000D0
      A_WB(25) = 1.000000D0
      A_WB(26) = 1.500000D0
      A_WB(27) = 2.250000D0
      A_WB(28) = -1.500000D0
      A_WB(29) = 0.750000D0
      A_WB(30) = 0.500000D0
      A_WB(31) = 0.500000D0
      A_WB(32) = 3.500000D0
      CALL SDCOM2(A_P, A_AC, A_WA, A_WB)
      WRITE (6, 900) 3
      DO 122 IDX_K = 1, 2048
         IF (A_P(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'P', IDX_K, A_P(IDX_K)
         END IF
  122 CONTINUE
      DO 123 IDX_K = 1, 2048
         IF (A_WB(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'WB', IDX_K, A_WB(IDX_K)
         END IF
  123 CONTINUE
      DO 124 IDX_K = 1, 2048
         IF (CMN_SDCOMX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SDCOMX', IDX_K, CMN_SDCOMX(IDX_K)
         END IF
  124 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
