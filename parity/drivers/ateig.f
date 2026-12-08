      PROGRAM ATEIDR
C     Auto-generated bit-exact parity driver for ATEIG (Rusty Etch).
      INTEGER A_M
      DOUBLE PRECISION A_A(2048)
      DOUBLE PRECISION A_RR(2048)
      DOUBLE PRECISION A_RI(2048)
      INTEGER A_IANA(2048)
      INTEGER A_IA
      REAL A_B(2048)
      REAL A_RRA(2048)
      REAL A_RRI(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_M = 2
      DO 101 IDX_K = 1, 2048
         A_A(IDX_K) = 0.0D0
  101 CONTINUE
      A_A(1) = -2.000000D0
      A_A(2) = -1.250000D0
      A_A(3) = 2.500000D0
      A_A(4) = -3.000000D0
      A_A(5) = 2.750000D0
      A_A(6) = -1.000000D0
      A_A(7) = 1.750000D0
      A_A(8) = 0.250000D0
      A_A(9) = 2.000000D0
      A_A(10) = 1.250000D0
      A_A(11) = -2.750000D0
      A_A(12) = 2.250000D0
      A_A(13) = -1.000000D0
      A_A(14) = 3.250000D0
      A_A(15) = 3.750000D0
      A_A(16) = 0.750000D0
      A_A(17) = 1.000000D0
      A_A(18) = 3.500000D0
      A_A(19) = 2.750000D0
      A_A(20) = -2.750000D0
      A_A(21) = 2.000000D0
      A_A(22) = 3.500000D0
      A_A(23) = -1.000000D0
      A_A(24) = 1.500000D0
      A_A(25) = 0.750000D0
      A_A(26) = 3.000000D0
      A_A(27) = -3.500000D0
      A_A(28) = 0.500000D0
      A_A(29) = -0.750000D0
      A_A(30) = 2.000000D0
      A_A(31) = -3.500000D0
      A_A(32) = 2.250000D0
      DO 102 IDX_K = 1, 2048
         A_RR(IDX_K) = 0.0D0
  102 CONTINUE
      A_RR(1) = -3.250000D0
      A_RR(2) = 3.500000D0
      A_RR(3) = 2.750000D0
      A_RR(4) = 3.000000D0
      A_RR(5) = 2.250000D0
      A_RR(6) = -2.500000D0
      A_RR(7) = -0.500000D0
      A_RR(8) = 2.250000D0
      A_RR(9) = 0.750000D0
      A_RR(10) = 3.250000D0
      A_RR(11) = 3.500000D0
      A_RR(12) = -1.750000D0
      A_RR(13) = 0.750000D0
      A_RR(14) = -2.000000D0
      A_RR(15) = -3.250000D0
      A_RR(16) = -3.750000D0
      A_RR(17) = -3.500000D0
      A_RR(18) = -2.750000D0
      A_RR(19) = -0.750000D0
      A_RR(20) = -3.500000D0
      A_RR(21) = 0.500000D0
      A_RR(22) = 3.750000D0
      A_RR(23) = -2.000000D0
      A_RR(24) = 1.750000D0
      A_RR(25) = -1.500000D0
      A_RR(26) = 1.750000D0
      A_RR(27) = 2.750000D0
      A_RR(28) = -0.250000D0
      A_RR(29) = -3.750000D0
      A_RR(30) = 2.000000D0
      A_RR(31) = 1.250000D0
      A_RR(32) = 2.000000D0
      DO 103 IDX_K = 1, 2048
         A_RI(IDX_K) = 0.0D0
  103 CONTINUE
      A_RI(1) = 3.750000D0
      A_RI(2) = 3.250000D0
      A_RI(3) = 2.000000D0
      A_RI(4) = 2.500000D0
      A_RI(5) = -1.000000D0
      A_RI(6) = -3.500000D0
      A_RI(7) = 3.250000D0
      A_RI(8) = 0.750000D0
      A_RI(9) = 2.250000D0
      A_RI(10) = -3.250000D0
      A_RI(11) = 2.500000D0
      A_RI(12) = 3.000000D0
      A_RI(13) = 3.500000D0
      A_RI(14) = 1.500000D0
      A_RI(15) = 1.500000D0
      A_RI(16) = -2.000000D0
      A_RI(17) = -1.500000D0
      A_RI(18) = 1.250000D0
      A_RI(19) = -2.250000D0
      A_RI(20) = 0.750000D0
      A_RI(21) = 0.750000D0
      A_RI(22) = 3.250000D0
      A_RI(23) = -2.000000D0
      A_RI(24) = -0.250000D0
      A_RI(25) = 2.750000D0
      A_RI(26) = 3.500000D0
      A_RI(27) = -1.000000D0
      A_RI(28) = -0.500000D0
      A_RI(29) = -2.750000D0
      A_RI(30) = 2.250000D0
      A_RI(31) = 3.500000D0
      A_RI(32) = -3.000000D0
      DO 104 IDX_K = 1, 2048
         A_IANA(IDX_K) = 0
  104 CONTINUE
      A_IANA(1) = 1
      A_IANA(2) = 2
      A_IANA(3) = 3
      A_IANA(4) = 4
      A_IANA(5) = 1
      A_IANA(6) = 2
      A_IANA(7) = 3
      A_IANA(8) = 4
      A_IANA(9) = 1
      A_IANA(10) = 2
      A_IANA(11) = 3
      A_IANA(12) = 4
      A_IANA(13) = 1
      A_IANA(14) = 2
      A_IANA(15) = 3
      A_IANA(16) = 4
      A_IANA(17) = 1
      A_IANA(18) = 2
      A_IANA(19) = 3
      A_IANA(20) = 4
      A_IANA(21) = 1
      A_IANA(22) = 2
      A_IANA(23) = 3
      A_IANA(24) = 4
      A_IANA(25) = 1
      A_IANA(26) = 2
      A_IANA(27) = 3
      A_IANA(28) = 4
      A_IANA(29) = 1
      A_IANA(30) = 2
      A_IANA(31) = 3
      A_IANA(32) = 4
      A_IA = 1
      DO 105 IDX_K = 1, 2048
         A_B(IDX_K) = 0.0E0
  105 CONTINUE
      A_B(1) = -3.500000E0
      A_B(2) = -3.750000E0
      A_B(3) = 0.750000E0
      A_B(4) = 3.750000E0
      A_B(5) = 0.750000E0
      A_B(6) = 1.250000E0
      A_B(7) = 1.500000E0
      A_B(8) = -2.250000E0
      A_B(9) = -1.250000E0
      A_B(10) = 3.000000E0
      A_B(11) = -2.250000E0
      A_B(12) = -0.250000E0
      A_B(13) = -0.500000E0
      A_B(14) = -2.250000E0
      A_B(15) = 0.750000E0
      A_B(16) = -1.500000E0
      A_B(17) = -3.500000E0
      A_B(18) = -3.500000E0
      A_B(19) = -0.250000E0
      A_B(20) = 3.000000E0
      A_B(21) = -3.000000E0
      A_B(22) = -0.250000E0
      A_B(23) = -0.500000E0
      A_B(24) = 0.750000E0
      A_B(25) = 3.750000E0
      A_B(26) = -0.500000E0
      A_B(27) = 2.250000E0
      A_B(28) = -3.250000E0
      A_B(29) = 3.250000E0
      A_B(30) = 2.750000E0
      A_B(31) = 3.000000E0
      A_B(32) = 1.750000E0
      DO 106 IDX_K = 1, 2048
         A_RRA(IDX_K) = 0.0E0
  106 CONTINUE
      A_RRA(1) = 3.000000E0
      A_RRA(2) = -1.750000E0
      A_RRA(3) = -1.750000E0
      A_RRA(4) = -3.500000E0
      A_RRA(5) = -1.000000E0
      A_RRA(6) = 0.250000E0
      A_RRA(7) = 3.250000E0
      A_RRA(8) = -1.500000E0
      A_RRA(9) = 3.000000E0
      A_RRA(10) = 3.750000E0
      A_RRA(11) = -0.500000E0
      A_RRA(12) = 1.750000E0
      A_RRA(13) = 2.500000E0
      A_RRA(14) = 1.750000E0
      A_RRA(15) = 1.250000E0
      A_RRA(16) = -1.000000E0
      A_RRA(17) = 1.750000E0
      A_RRA(18) = 0.750000E0
      A_RRA(19) = -2.500000E0
      A_RRA(20) = 1.000000E0
      A_RRA(21) = 3.000000E0
      A_RRA(22) = -2.250000E0
      A_RRA(23) = 1.250000E0
      A_RRA(24) = -1.250000E0
      A_RRA(25) = -3.250000E0
      A_RRA(26) = -2.000000E0
      A_RRA(27) = 0.750000E0
      A_RRA(28) = -2.250000E0
      A_RRA(29) = 1.000000E0
      A_RRA(30) = -1.500000E0
      A_RRA(31) = 1.000000E0
      A_RRA(32) = 1.000000E0
      DO 107 IDX_K = 1, 2048
         A_RRI(IDX_K) = 0.0E0
  107 CONTINUE
      A_RRI(1) = 1.750000E0
      A_RRI(2) = -2.000000E0
      A_RRI(3) = 1.000000E0
      A_RRI(4) = 0.750000E0
      A_RRI(5) = 0.500000E0
      A_RRI(6) = 2.750000E0
      A_RRI(7) = 0.500000E0
      A_RRI(8) = 0.750000E0
      A_RRI(9) = -1.000000E0
      A_RRI(10) = -2.250000E0
      A_RRI(11) = -3.250000E0
      A_RRI(12) = -3.250000E0
      A_RRI(13) = -2.750000E0
      A_RRI(14) = -3.250000E0
      A_RRI(15) = -3.500000E0
      A_RRI(16) = -3.500000E0
      A_RRI(17) = 0.750000E0
      A_RRI(18) = 1.500000E0
      A_RRI(19) = 0.750000E0
      A_RRI(20) = 0.500000E0
      A_RRI(21) = -1.500000E0
      A_RRI(22) = 0.750000E0
      A_RRI(23) = 1.250000E0
      A_RRI(24) = 1.000000E0
      A_RRI(25) = 2.750000E0
      A_RRI(26) = 3.000000E0
      A_RRI(27) = -0.500000E0
      A_RRI(28) = 3.000000E0
      A_RRI(29) = 1.750000E0
      A_RRI(30) = -3.250000E0
      A_RRI(31) = 2.250000E0
      A_RRI(32) = -1.500000E0
      CALL ATEIG(A_M, A_A, A_RR, A_RI, A_IANA, A_IA, A_B, A_RRA, A_RRI)
      WRITE (6, 900) 1
      DO 108 IDX_K = 1, 2048
         IF (A_A(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'A', IDX_K, A_A(IDX_K)
         END IF
  108 CONTINUE
      DO 109 IDX_K = 1, 2048
         IF (A_RR(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'RR', IDX_K, A_RR(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (A_RI(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'RI', IDX_K, A_RI(IDX_K)
         END IF
  110 CONTINUE
      DO 111 IDX_K = 1, 2048
         IF (A_IANA(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IANA', IDX_K, A_IANA(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  112 CONTINUE
      DO 113 IDX_K = 1, 2048
         IF (A_RRA(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'RRA', IDX_K, A_RRA(IDX_K)
         END IF
  113 CONTINUE
      DO 114 IDX_K = 1, 2048
         IF (A_RRI(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'RRI', IDX_K, A_RRI(IDX_K)
         END IF
  114 CONTINUE
C     ---- CASE 2 ----
      A_M = 1
      DO 115 IDX_K = 1, 2048
         A_A(IDX_K) = 0.0D0
  115 CONTINUE
      A_A(1) = 1.500000D0
      A_A(2) = 3.500000D0
      A_A(3) = 1.000000D0
      A_A(4) = 1.500000D0
      A_A(5) = -2.000000D0
      A_A(6) = -1.000000D0
      A_A(7) = 2.250000D0
      A_A(8) = 1.500000D0
      A_A(9) = -0.250000D0
      A_A(10) = 1.250000D0
      A_A(11) = 1.500000D0
      A_A(12) = 3.750000D0
      A_A(13) = -2.750000D0
      A_A(14) = 2.500000D0
      A_A(15) = -2.750000D0
      A_A(16) = 1.500000D0
      A_A(17) = -2.500000D0
      A_A(18) = 0.750000D0
      A_A(19) = -0.500000D0
      A_A(20) = -3.500000D0
      A_A(21) = 0.750000D0
      A_A(22) = 2.500000D0
      A_A(23) = 2.000000D0
      A_A(24) = -3.500000D0
      A_A(25) = -1.250000D0
      A_A(26) = -1.000000D0
      A_A(27) = 1.250000D0
      A_A(28) = 3.250000D0
      A_A(29) = -1.250000D0
      A_A(30) = 2.750000D0
      A_A(31) = 1.500000D0
      A_A(32) = 0.500000D0
      DO 116 IDX_K = 1, 2048
         A_RR(IDX_K) = 0.0D0
  116 CONTINUE
      A_RR(1) = 2.000000D0
      A_RR(2) = -1.250000D0
      A_RR(3) = -3.500000D0
      A_RR(4) = 3.250000D0
      A_RR(5) = -2.000000D0
      A_RR(6) = 1.000000D0
      A_RR(7) = 0.500000D0
      A_RR(8) = 3.500000D0
      A_RR(9) = -3.250000D0
      A_RR(10) = 3.250000D0
      A_RR(11) = 0.500000D0
      A_RR(12) = 3.000000D0
      A_RR(13) = 0.750000D0
      A_RR(14) = 1.500000D0
      A_RR(15) = 1.500000D0
      A_RR(16) = -3.750000D0
      A_RR(17) = 2.500000D0
      A_RR(18) = 0.750000D0
      A_RR(19) = -2.000000D0
      A_RR(20) = -2.000000D0
      A_RR(21) = -2.000000D0
      A_RR(22) = 1.750000D0
      A_RR(23) = 2.500000D0
      A_RR(24) = -2.750000D0
      A_RR(25) = -2.250000D0
      A_RR(26) = -3.500000D0
      A_RR(27) = 1.250000D0
      A_RR(28) = 2.000000D0
      A_RR(29) = 2.750000D0
      A_RR(30) = 1.750000D0
      A_RR(31) = -3.750000D0
      A_RR(32) = 2.500000D0
      DO 117 IDX_K = 1, 2048
         A_RI(IDX_K) = 0.0D0
  117 CONTINUE
      A_RI(1) = -3.250000D0
      A_RI(2) = 0.750000D0
      A_RI(3) = -1.000000D0
      A_RI(4) = -3.750000D0
      A_RI(5) = 3.750000D0
      A_RI(6) = -1.750000D0
      A_RI(7) = -2.000000D0
      A_RI(8) = 3.750000D0
      A_RI(9) = 0.750000D0
      A_RI(10) = 3.500000D0
      A_RI(11) = -3.250000D0
      A_RI(12) = -0.250000D0
      A_RI(13) = 1.500000D0
      A_RI(14) = -1.500000D0
      A_RI(15) = 1.250000D0
      A_RI(16) = 3.000000D0
      A_RI(17) = -3.500000D0
      A_RI(18) = 3.250000D0
      A_RI(19) = 1.000000D0
      A_RI(20) = 2.000000D0
      A_RI(21) = -2.000000D0
      A_RI(22) = 2.250000D0
      A_RI(23) = -2.500000D0
      A_RI(24) = -2.750000D0
      A_RI(25) = 0.250000D0
      A_RI(26) = 2.250000D0
      A_RI(27) = -0.500000D0
      A_RI(28) = -2.000000D0
      A_RI(29) = 0.750000D0
      A_RI(30) = 3.000000D0
      A_RI(31) = -1.250000D0
      A_RI(32) = -0.750000D0
      DO 118 IDX_K = 1, 2048
         A_IANA(IDX_K) = 0
  118 CONTINUE
      A_IANA(1) = 4
      A_IANA(2) = 1
      A_IANA(3) = 2
      A_IANA(4) = 3
      A_IANA(5) = 4
      A_IANA(6) = 1
      A_IANA(7) = 2
      A_IANA(8) = 3
      A_IANA(9) = 4
      A_IANA(10) = 1
      A_IANA(11) = 2
      A_IANA(12) = 3
      A_IANA(13) = 4
      A_IANA(14) = 1
      A_IANA(15) = 2
      A_IANA(16) = 3
      A_IANA(17) = 4
      A_IANA(18) = 1
      A_IANA(19) = 2
      A_IANA(20) = 3
      A_IANA(21) = 4
      A_IANA(22) = 1
      A_IANA(23) = 2
      A_IANA(24) = 3
      A_IANA(25) = 4
      A_IANA(26) = 1
      A_IANA(27) = 2
      A_IANA(28) = 3
      A_IANA(29) = 4
      A_IANA(30) = 1
      A_IANA(31) = 2
      A_IANA(32) = 3
      A_IA = 1
      DO 119 IDX_K = 1, 2048
         A_B(IDX_K) = 0.0E0
  119 CONTINUE
      A_B(1) = -1.000000E0
      A_B(2) = 3.250000E0
      A_B(3) = -0.750000E0
      A_B(4) = 0.750000E0
      A_B(5) = -3.500000E0
      A_B(6) = 3.750000E0
      A_B(7) = 1.250000E0
      A_B(8) = -2.250000E0
      A_B(9) = 1.000000E0
      A_B(10) = -1.250000E0
      A_B(11) = -1.500000E0
      A_B(12) = 0.500000E0
      A_B(13) = -1.750000E0
      A_B(14) = -2.750000E0
      A_B(15) = 3.500000E0
      A_B(16) = 3.000000E0
      A_B(17) = -1.250000E0
      A_B(18) = 0.750000E0
      A_B(19) = 3.750000E0
      A_B(20) = -0.500000E0
      A_B(21) = -3.000000E0
      A_B(22) = 3.750000E0
      A_B(23) = 1.000000E0
      A_B(24) = -3.500000E0
      A_B(25) = 1.500000E0
      A_B(26) = 0.750000E0
      A_B(27) = -0.750000E0
      A_B(28) = -3.250000E0
      A_B(29) = 0.500000E0
      A_B(30) = 3.750000E0
      A_B(31) = 2.000000E0
      A_B(32) = -2.500000E0
      DO 120 IDX_K = 1, 2048
         A_RRA(IDX_K) = 0.0E0
  120 CONTINUE
      A_RRA(1) = -1.250000E0
      A_RRA(2) = -2.250000E0
      A_RRA(3) = 1.750000E0
      A_RRA(4) = -1.000000E0
      A_RRA(5) = -3.250000E0
      A_RRA(6) = -2.250000E0
      A_RRA(7) = 1.750000E0
      A_RRA(8) = -0.750000E0
      A_RRA(9) = -1.750000E0
      A_RRA(10) = -0.750000E0
      A_RRA(11) = -2.000000E0
      A_RRA(12) = 2.750000E0
      A_RRA(13) = 1.000000E0
      A_RRA(14) = -2.750000E0
      A_RRA(15) = 0.500000E0
      A_RRA(16) = 0.750000E0
      A_RRA(17) = 0.750000E0
      A_RRA(18) = -3.750000E0
      A_RRA(19) = -1.250000E0
      A_RRA(20) = 2.500000E0
      A_RRA(21) = 0.750000E0
      A_RRA(22) = 0.250000E0
      A_RRA(23) = -0.250000E0
      A_RRA(24) = -2.250000E0
      A_RRA(25) = 3.500000E0
      A_RRA(26) = -2.250000E0
      A_RRA(27) = -3.250000E0
      A_RRA(28) = 3.000000E0
      A_RRA(29) = 0.750000E0
      A_RRA(30) = -2.250000E0
      A_RRA(31) = -1.250000E0
      A_RRA(32) = 1.750000E0
      DO 121 IDX_K = 1, 2048
         A_RRI(IDX_K) = 0.0E0
  121 CONTINUE
      A_RRI(1) = -0.250000E0
      A_RRI(2) = -3.500000E0
      A_RRI(3) = 0.750000E0
      A_RRI(4) = -2.500000E0
      A_RRI(5) = -2.500000E0
      A_RRI(6) = -2.750000E0
      A_RRI(7) = 1.250000E0
      A_RRI(8) = -3.250000E0
      A_RRI(9) = -2.250000E0
      A_RRI(10) = 3.250000E0
      A_RRI(11) = -1.000000E0
      A_RRI(12) = -2.250000E0
      A_RRI(13) = 0.750000E0
      A_RRI(14) = 1.250000E0
      A_RRI(15) = 3.000000E0
      A_RRI(16) = -3.750000E0
      A_RRI(17) = 2.250000E0
      A_RRI(18) = -2.750000E0
      A_RRI(19) = 0.750000E0
      A_RRI(20) = -0.500000E0
      A_RRI(21) = 2.250000E0
      A_RRI(22) = -0.250000E0
      A_RRI(23) = 2.250000E0
      A_RRI(24) = 0.750000E0
      A_RRI(25) = -1.500000E0
      A_RRI(26) = 2.000000E0
      A_RRI(27) = 1.250000E0
      A_RRI(28) = -0.750000E0
      A_RRI(29) = -3.500000E0
      A_RRI(30) = 0.750000E0
      A_RRI(31) = 0.750000E0
      A_RRI(32) = -2.000000E0
      CALL ATEIG(A_M, A_A, A_RR, A_RI, A_IANA, A_IA, A_B, A_RRA, A_RRI)
      WRITE (6, 900) 2
      DO 122 IDX_K = 1, 2048
         IF (A_A(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'A', IDX_K, A_A(IDX_K)
         END IF
  122 CONTINUE
      DO 123 IDX_K = 1, 2048
         IF (A_RR(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'RR', IDX_K, A_RR(IDX_K)
         END IF
  123 CONTINUE
      DO 124 IDX_K = 1, 2048
         IF (A_RI(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'RI', IDX_K, A_RI(IDX_K)
         END IF
  124 CONTINUE
      DO 125 IDX_K = 1, 2048
         IF (A_IANA(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IANA', IDX_K, A_IANA(IDX_K)
         END IF
  125 CONTINUE
      DO 126 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  126 CONTINUE
      DO 127 IDX_K = 1, 2048
         IF (A_RRA(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'RRA', IDX_K, A_RRA(IDX_K)
         END IF
  127 CONTINUE
      DO 128 IDX_K = 1, 2048
         IF (A_RRI(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'RRI', IDX_K, A_RRI(IDX_K)
         END IF
  128 CONTINUE
C     ---- CASE 3 ----
      A_M = 1
      DO 129 IDX_K = 1, 2048
         A_A(IDX_K) = 0.0D0
  129 CONTINUE
      A_A(1) = -1.000000D0
      A_A(2) = -1.500000D0
      A_A(3) = 0.250000D0
      A_A(4) = 3.250000D0
      A_A(5) = 2.500000D0
      A_A(6) = -3.500000D0
      A_A(7) = 2.250000D0
      A_A(8) = 3.500000D0
      A_A(9) = -0.500000D0
      A_A(10) = 1.500000D0
      A_A(11) = -1.750000D0
      A_A(12) = 2.750000D0
      A_A(13) = -3.000000D0
      A_A(14) = 1.750000D0
      A_A(15) = 2.500000D0
      A_A(16) = 0.750000D0
      A_A(17) = 3.750000D0
      A_A(18) = 3.750000D0
      A_A(19) = 1.250000D0
      A_A(20) = 1.750000D0
      A_A(21) = -3.250000D0
      A_A(22) = 2.250000D0
      A_A(23) = -2.250000D0
      A_A(24) = 1.250000D0
      A_A(25) = 2.000000D0
      A_A(26) = -3.250000D0
      A_A(27) = 1.500000D0
      A_A(28) = 1.500000D0
      A_A(29) = 0.500000D0
      A_A(30) = 0.500000D0
      A_A(31) = -2.750000D0
      A_A(32) = -0.250000D0
      DO 130 IDX_K = 1, 2048
         A_RR(IDX_K) = 0.0D0
  130 CONTINUE
      A_RR(1) = -0.750000D0
      A_RR(2) = -0.750000D0
      A_RR(3) = 1.500000D0
      A_RR(4) = 1.000000D0
      A_RR(5) = 3.000000D0
      A_RR(6) = 0.500000D0
      A_RR(7) = 3.250000D0
      A_RR(8) = -2.750000D0
      A_RR(9) = -2.500000D0
      A_RR(10) = -2.250000D0
      A_RR(11) = 3.750000D0
      A_RR(12) = 2.000000D0
      A_RR(13) = -0.250000D0
      A_RR(14) = 0.500000D0
      A_RR(15) = 1.500000D0
      A_RR(16) = -2.500000D0
      A_RR(17) = 3.250000D0
      A_RR(18) = -3.250000D0
      A_RR(19) = -1.250000D0
      A_RR(20) = -1.000000D0
      A_RR(21) = -2.250000D0
      A_RR(22) = 0.250000D0
      A_RR(23) = 2.250000D0
      A_RR(24) = -2.750000D0
      A_RR(25) = 3.750000D0
      A_RR(26) = 0.500000D0
      A_RR(27) = 1.500000D0
      A_RR(28) = 0.750000D0
      A_RR(29) = -2.000000D0
      A_RR(30) = -0.750000D0
      A_RR(31) = 3.750000D0
      A_RR(32) = 0.750000D0
      DO 131 IDX_K = 1, 2048
         A_RI(IDX_K) = 0.0D0
  131 CONTINUE
      A_RI(1) = 2.000000D0
      A_RI(2) = -2.500000D0
      A_RI(3) = 0.250000D0
      A_RI(4) = 1.000000D0
      A_RI(5) = 1.500000D0
      A_RI(6) = -2.500000D0
      A_RI(7) = 1.250000D0
      A_RI(8) = 0.750000D0
      A_RI(9) = -2.750000D0
      A_RI(10) = 0.750000D0
      A_RI(11) = 3.250000D0
      A_RI(12) = 1.250000D0
      A_RI(13) = -2.500000D0
      A_RI(14) = -1.500000D0
      A_RI(15) = 0.500000D0
      A_RI(16) = 0.750000D0
      A_RI(17) = 1.250000D0
      A_RI(18) = -2.000000D0
      A_RI(19) = -3.500000D0
      A_RI(20) = 2.750000D0
      A_RI(21) = 3.250000D0
      A_RI(22) = -0.250000D0
      A_RI(23) = 0.750000D0
      A_RI(24) = -2.750000D0
      A_RI(25) = 0.750000D0
      A_RI(26) = 1.500000D0
      A_RI(27) = -1.000000D0
      A_RI(28) = 0.750000D0
      A_RI(29) = 0.250000D0
      A_RI(30) = -1.000000D0
      A_RI(31) = 0.500000D0
      A_RI(32) = -1.500000D0
      DO 132 IDX_K = 1, 2048
         A_IANA(IDX_K) = 0
  132 CONTINUE
      A_IANA(1) = 3
      A_IANA(2) = 4
      A_IANA(3) = 1
      A_IANA(4) = 2
      A_IANA(5) = 3
      A_IANA(6) = 4
      A_IANA(7) = 1
      A_IANA(8) = 2
      A_IANA(9) = 3
      A_IANA(10) = 4
      A_IANA(11) = 1
      A_IANA(12) = 2
      A_IANA(13) = 3
      A_IANA(14) = 4
      A_IANA(15) = 1
      A_IANA(16) = 2
      A_IANA(17) = 3
      A_IANA(18) = 4
      A_IANA(19) = 1
      A_IANA(20) = 2
      A_IANA(21) = 3
      A_IANA(22) = 4
      A_IANA(23) = 1
      A_IANA(24) = 2
      A_IANA(25) = 3
      A_IANA(26) = 4
      A_IANA(27) = 1
      A_IANA(28) = 2
      A_IANA(29) = 3
      A_IANA(30) = 4
      A_IANA(31) = 1
      A_IANA(32) = 2
      A_IA = 3
      DO 133 IDX_K = 1, 2048
         A_B(IDX_K) = 0.0E0
  133 CONTINUE
      A_B(1) = 2.500000E0
      A_B(2) = 1.000000E0
      A_B(3) = -1.000000E0
      A_B(4) = 0.750000E0
      A_B(5) = 1.000000E0
      A_B(6) = 0.250000E0
      A_B(7) = -0.750000E0
      A_B(8) = -2.250000E0
      A_B(9) = 0.750000E0
      A_B(10) = 3.500000E0
      A_B(11) = -1.500000E0
      A_B(12) = 2.750000E0
      A_B(13) = 2.500000E0
      A_B(14) = 1.500000E0
      A_B(15) = -1.750000E0
      A_B(16) = -2.500000E0
      A_B(17) = 1.250000E0
      A_B(18) = -0.750000E0
      A_B(19) = 1.000000E0
      A_B(20) = -0.750000E0
      A_B(21) = -0.500000E0
      A_B(22) = 3.000000E0
      A_B(23) = 0.250000E0
      A_B(24) = -0.500000E0
      A_B(25) = -2.750000E0
      A_B(26) = 2.250000E0
      A_B(27) = -2.250000E0
      A_B(28) = 1.000000E0
      A_B(29) = 1.750000E0
      A_B(30) = -2.000000E0
      A_B(31) = -2.750000E0
      A_B(32) = -1.000000E0
      DO 134 IDX_K = 1, 2048
         A_RRA(IDX_K) = 0.0E0
  134 CONTINUE
      A_RRA(1) = 1.750000E0
      A_RRA(2) = -0.750000E0
      A_RRA(3) = -2.250000E0
      A_RRA(4) = -2.500000E0
      A_RRA(5) = -2.250000E0
      A_RRA(6) = 3.750000E0
      A_RRA(7) = 1.500000E0
      A_RRA(8) = -0.250000E0
      A_RRA(9) = 3.750000E0
      A_RRA(10) = 3.500000E0
      A_RRA(11) = -3.250000E0
      A_RRA(12) = 2.000000E0
      A_RRA(13) = -1.750000E0
      A_RRA(14) = -3.250000E0
      A_RRA(15) = 2.000000E0
      A_RRA(16) = 2.000000E0
      A_RRA(17) = -1.750000E0
      A_RRA(18) = 1.000000E0
      A_RRA(19) = -2.750000E0
      A_RRA(20) = 3.000000E0
      A_RRA(21) = 3.000000E0
      A_RRA(22) = 3.000000E0
      A_RRA(23) = 3.000000E0
      A_RRA(24) = -2.750000E0
      A_RRA(25) = -0.250000E0
      A_RRA(26) = 0.250000E0
      A_RRA(27) = 0.500000E0
      A_RRA(28) = -0.750000E0
      A_RRA(29) = 1.000000E0
      A_RRA(30) = 2.500000E0
      A_RRA(31) = 3.750000E0
      A_RRA(32) = -3.000000E0
      DO 135 IDX_K = 1, 2048
         A_RRI(IDX_K) = 0.0E0
  135 CONTINUE
      A_RRI(1) = -3.500000E0
      A_RRI(2) = -3.250000E0
      A_RRI(3) = 1.500000E0
      A_RRI(4) = 1.750000E0
      A_RRI(5) = -3.750000E0
      A_RRI(6) = -2.500000E0
      A_RRI(7) = -1.000000E0
      A_RRI(8) = -1.750000E0
      A_RRI(9) = 2.500000E0
      A_RRI(10) = 0.500000E0
      A_RRI(11) = 3.250000E0
      A_RRI(12) = -0.750000E0
      A_RRI(13) = -2.000000E0
      A_RRI(14) = 1.750000E0
      A_RRI(15) = -3.750000E0
      A_RRI(16) = -3.250000E0
      A_RRI(17) = 1.250000E0
      A_RRI(18) = -0.250000E0
      A_RRI(19) = 2.750000E0
      A_RRI(20) = -2.250000E0
      A_RRI(21) = -3.750000E0
      A_RRI(22) = -3.000000E0
      A_RRI(23) = -2.250000E0
      A_RRI(24) = 3.500000E0
      A_RRI(25) = -3.750000E0
      A_RRI(26) = -0.750000E0
      A_RRI(27) = -3.250000E0
      A_RRI(28) = -1.000000E0
      A_RRI(29) = 3.500000E0
      A_RRI(30) = -0.500000E0
      A_RRI(31) = 2.500000E0
      A_RRI(32) = -1.500000E0
      CALL ATEIG(A_M, A_A, A_RR, A_RI, A_IANA, A_IA, A_B, A_RRA, A_RRI)
      WRITE (6, 900) 3
      DO 136 IDX_K = 1, 2048
         IF (A_A(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'A', IDX_K, A_A(IDX_K)
         END IF
  136 CONTINUE
      DO 137 IDX_K = 1, 2048
         IF (A_RR(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'RR', IDX_K, A_RR(IDX_K)
         END IF
  137 CONTINUE
      DO 138 IDX_K = 1, 2048
         IF (A_RI(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'RI', IDX_K, A_RI(IDX_K)
         END IF
  138 CONTINUE
      DO 139 IDX_K = 1, 2048
         IF (A_IANA(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IANA', IDX_K, A_IANA(IDX_K)
         END IF
  139 CONTINUE
      DO 140 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  140 CONTINUE
      DO 141 IDX_K = 1, 2048
         IF (A_RRA(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'RRA', IDX_K, A_RRA(IDX_K)
         END IF
  141 CONTINUE
      DO 142 IDX_K = 1, 2048
         IF (A_RRI(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'RRI', IDX_K, A_RRI(IDX_K)
         END IF
  142 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
