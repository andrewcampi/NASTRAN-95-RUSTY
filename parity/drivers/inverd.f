      PROGRAM INVEDR
C     Auto-generated bit-exact parity driver for INVERD (Rusty Etch).
      INTEGER CMN_MACHIN(2048)
      COMMON /MACHIN/ CMN_MACHIN
      INTEGER A_NDIM
      DOUBLE PRECISION A_A(2048)
      INTEGER A_N
      DOUBLE PRECISION A_B(2048)
      INTEGER A_M
      DOUBLE PRECISION A_DETERM
      INTEGER A_ISING
      INTEGER A_INDEX(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 1
  101 CONTINUE
      CMN_MACHIN(1) = 2
      CMN_MACHIN(2) = 3
      CMN_MACHIN(3) = 4
      CMN_MACHIN(4) = 1
      CMN_MACHIN(5) = 2
      CMN_MACHIN(6) = 3
      CMN_MACHIN(7) = 4
      CMN_MACHIN(8) = 1
      CMN_MACHIN(9) = 2
      CMN_MACHIN(10) = 3
      CMN_MACHIN(11) = 4
      CMN_MACHIN(12) = 1
      CMN_MACHIN(13) = 2
      CMN_MACHIN(14) = 3
      CMN_MACHIN(15) = 4
      CMN_MACHIN(16) = 1
      A_NDIM = 6
      DO 102 IDX_K = 1, 2048
         A_A(IDX_K) = 1.0D0
  102 CONTINUE
      A_A(1) = -1.500000D0
      A_A(2) = 1.000000D0
      A_A(3) = 2.000000D0
      A_A(4) = 3.000000D0
      A_A(5) = 0.750000D0
      A_A(6) = -0.250000D0
      A_A(7) = -1.250000D0
      A_A(8) = 1.750000D0
      A_A(9) = -1.750000D0
      A_A(10) = -0.750000D0
      A_A(11) = 3.500000D0
      A_A(12) = -2.250000D0
      A_A(13) = 3.500000D0
      A_A(14) = -2.000000D0
      A_A(15) = -1.000000D0
      A_A(16) = -2.250000D0
      A_A(17) = -2.750000D0
      A_A(18) = 2.750000D0
      A_A(19) = 3.000000D0
      A_A(20) = -0.250000D0
      A_A(21) = 0.750000D0
      A_A(22) = 1.750000D0
      A_A(23) = 3.250000D0
      A_A(24) = 3.500000D0
      A_A(25) = 0.500000D0
      A_A(26) = -2.000000D0
      A_A(27) = 3.500000D0
      A_A(28) = -3.250000D0
      A_A(29) = 1.000000D0
      A_A(30) = -0.250000D0
      A_A(31) = 3.500000D0
      A_A(32) = -3.000000D0
      A_N = 4
      DO 103 IDX_K = 1, 2048
         A_B(IDX_K) = 1.0D0
  103 CONTINUE
      A_B(1) = 1.500000D0
      A_B(2) = -1.250000D0
      A_B(3) = 1.250000D0
      A_B(4) = 1.000000D0
      A_B(5) = -1.250000D0
      A_B(6) = 0.500000D0
      A_B(7) = 3.250000D0
      A_B(8) = -0.750000D0
      A_B(9) = 0.750000D0
      A_B(10) = 3.750000D0
      A_B(11) = 2.500000D0
      A_B(12) = 2.750000D0
      A_B(13) = -0.250000D0
      A_B(14) = -3.250000D0
      A_B(15) = -1.250000D0
      A_B(16) = 2.000000D0
      A_B(17) = 1.750000D0
      A_B(18) = 0.750000D0
      A_B(19) = 3.000000D0
      A_B(20) = -3.250000D0
      A_B(21) = -3.000000D0
      A_B(22) = 1.750000D0
      A_B(23) = -0.250000D0
      A_B(24) = 1.500000D0
      A_B(25) = 2.250000D0
      A_B(26) = -1.500000D0
      A_B(27) = -2.250000D0
      A_B(28) = 1.750000D0
      A_B(29) = -1.250000D0
      A_B(30) = 1.250000D0
      A_B(31) = 2.000000D0
      A_B(32) = 0.250000D0
      A_M = 2
      A_DETERM = 3.250000D0
      A_ISING = 3
      DO 104 IDX_K = 1, 2048
         A_INDEX(IDX_K) = 1
  104 CONTINUE
      A_INDEX(1) = 1
      A_INDEX(2) = 2
      A_INDEX(3) = 3
      A_INDEX(4) = 4
      A_INDEX(5) = 1
      A_INDEX(6) = 2
      A_INDEX(7) = 3
      A_INDEX(8) = 4
      A_INDEX(9) = 1
      A_INDEX(10) = 2
      A_INDEX(11) = 3
      A_INDEX(12) = 4
      A_INDEX(13) = 1
      A_INDEX(14) = 2
      A_INDEX(15) = 3
      A_INDEX(16) = 4
      A_INDEX(17) = 1
      A_INDEX(18) = 2
      A_INDEX(19) = 3
      A_INDEX(20) = 4
      A_INDEX(21) = 1
      A_INDEX(22) = 2
      A_INDEX(23) = 3
      A_INDEX(24) = 4
      A_INDEX(25) = 1
      A_INDEX(26) = 2
      A_INDEX(27) = 3
      A_INDEX(28) = 4
      A_INDEX(29) = 1
      A_INDEX(30) = 2
      A_INDEX(31) = 3
      A_INDEX(32) = 4
      CALL INVERD(A_NDIM, A_A, A_N, A_B, A_M, A_DETERM, A_ISING, A_INDEX)
      WRITE (6, 900) 1
      DO 105 IDX_K = 1, 2048
         IF (A_A(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'A', IDX_K, A_A(IDX_K)
         END IF
  105 CONTINUE
      DO 106 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'B', IDX_K, A_B(IDX_K)
         END IF
  106 CONTINUE
      WRITE (6, 916) 'DETERM', 1, A_DETERM
      WRITE (6, 908) 'ISING', 1, A_ISING
      DO 107 IDX_K = 1, 2048
         IF (A_INDEX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'INDEX', IDX_K, A_INDEX(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_MACHIN(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MACHIN', IDX_K, CMN_MACHIN(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 2 ----
      DO 109 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 1
  109 CONTINUE
      CMN_MACHIN(1) = 1
      CMN_MACHIN(2) = 2
      CMN_MACHIN(3) = 3
      CMN_MACHIN(4) = 4
      CMN_MACHIN(5) = 1
      CMN_MACHIN(6) = 2
      CMN_MACHIN(7) = 3
      CMN_MACHIN(8) = 4
      CMN_MACHIN(9) = 1
      CMN_MACHIN(10) = 2
      CMN_MACHIN(11) = 3
      CMN_MACHIN(12) = 4
      CMN_MACHIN(13) = 1
      CMN_MACHIN(14) = 2
      CMN_MACHIN(15) = 3
      CMN_MACHIN(16) = 4
      A_NDIM = 6
      DO 110 IDX_K = 1, 2048
         A_A(IDX_K) = 1.0D0
  110 CONTINUE
      A_A(1) = -3.750000D0
      A_A(2) = 0.750000D0
      A_A(3) = -2.250000D0
      A_A(4) = 1.750000D0
      A_A(5) = -0.750000D0
      A_A(6) = 3.000000D0
      A_A(7) = 2.500000D0
      A_A(8) = 0.750000D0
      A_A(9) = -1.750000D0
      A_A(10) = 3.250000D0
      A_A(11) = -2.000000D0
      A_A(12) = -2.250000D0
      A_A(13) = 3.250000D0
      A_A(14) = 1.750000D0
      A_A(15) = -3.500000D0
      A_A(16) = -3.500000D0
      A_A(17) = -1.750000D0
      A_A(18) = -0.750000D0
      A_A(19) = -2.750000D0
      A_A(20) = 0.750000D0
      A_A(21) = -2.500000D0
      A_A(22) = -1.750000D0
      A_A(23) = -0.500000D0
      A_A(24) = 3.000000D0
      A_A(25) = -1.000000D0
      A_A(26) = -2.250000D0
      A_A(27) = -2.000000D0
      A_A(28) = 0.750000D0
      A_A(29) = 3.000000D0
      A_A(30) = -2.500000D0
      A_A(31) = 0.750000D0
      A_A(32) = -3.250000D0
      A_N = 3
      DO 111 IDX_K = 1, 2048
         A_B(IDX_K) = 1.0D0
  111 CONTINUE
      A_B(1) = -2.500000D0
      A_B(2) = 2.000000D0
      A_B(3) = -1.000000D0
      A_B(4) = 1.750000D0
      A_B(5) = 2.500000D0
      A_B(6) = -0.750000D0
      A_B(7) = -3.500000D0
      A_B(8) = 3.250000D0
      A_B(9) = -1.500000D0
      A_B(10) = 1.500000D0
      A_B(11) = -3.250000D0
      A_B(12) = -0.500000D0
      A_B(13) = -2.000000D0
      A_B(14) = 3.750000D0
      A_B(15) = 3.250000D0
      A_B(16) = 3.750000D0
      A_B(17) = 3.250000D0
      A_B(18) = 0.500000D0
      A_B(19) = -0.250000D0
      A_B(20) = -2.250000D0
      A_B(21) = 3.250000D0
      A_B(22) = -2.750000D0
      A_B(23) = -0.500000D0
      A_B(24) = 0.750000D0
      A_B(25) = -0.500000D0
      A_B(26) = 1.750000D0
      A_B(27) = 3.250000D0
      A_B(28) = -0.250000D0
      A_B(29) = 0.750000D0
      A_B(30) = -1.000000D0
      A_B(31) = 3.000000D0
      A_B(32) = -0.500000D0
      A_M = 1
      A_DETERM = -2.250000D0
      A_ISING = 1
      DO 112 IDX_K = 1, 2048
         A_INDEX(IDX_K) = 1
  112 CONTINUE
      A_INDEX(1) = 4
      A_INDEX(2) = 1
      A_INDEX(3) = 2
      A_INDEX(4) = 3
      A_INDEX(5) = 4
      A_INDEX(6) = 1
      A_INDEX(7) = 2
      A_INDEX(8) = 3
      A_INDEX(9) = 4
      A_INDEX(10) = 1
      A_INDEX(11) = 2
      A_INDEX(12) = 3
      A_INDEX(13) = 4
      A_INDEX(14) = 1
      A_INDEX(15) = 2
      A_INDEX(16) = 3
      A_INDEX(17) = 4
      A_INDEX(18) = 1
      A_INDEX(19) = 2
      A_INDEX(20) = 3
      A_INDEX(21) = 4
      A_INDEX(22) = 1
      A_INDEX(23) = 2
      A_INDEX(24) = 3
      A_INDEX(25) = 4
      A_INDEX(26) = 1
      A_INDEX(27) = 2
      A_INDEX(28) = 3
      A_INDEX(29) = 4
      A_INDEX(30) = 1
      A_INDEX(31) = 2
      A_INDEX(32) = 3
      CALL INVERD(A_NDIM, A_A, A_N, A_B, A_M, A_DETERM, A_ISING, A_INDEX)
      WRITE (6, 900) 2
      DO 113 IDX_K = 1, 2048
         IF (A_A(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'A', IDX_K, A_A(IDX_K)
         END IF
  113 CONTINUE
      DO 114 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'B', IDX_K, A_B(IDX_K)
         END IF
  114 CONTINUE
      WRITE (6, 916) 'DETERM', 1, A_DETERM
      WRITE (6, 908) 'ISING', 1, A_ISING
      DO 115 IDX_K = 1, 2048
         IF (A_INDEX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'INDEX', IDX_K, A_INDEX(IDX_K)
         END IF
  115 CONTINUE
      DO 116 IDX_K = 1, 2048
         IF (CMN_MACHIN(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MACHIN', IDX_K, CMN_MACHIN(IDX_K)
         END IF
  116 CONTINUE
C     ---- CASE 3 ----
      DO 117 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 1
  117 CONTINUE
      CMN_MACHIN(1) = 4
      CMN_MACHIN(2) = 1
      CMN_MACHIN(3) = 2
      CMN_MACHIN(4) = 3
      CMN_MACHIN(5) = 4
      CMN_MACHIN(6) = 1
      CMN_MACHIN(7) = 2
      CMN_MACHIN(8) = 3
      CMN_MACHIN(9) = 4
      CMN_MACHIN(10) = 1
      CMN_MACHIN(11) = 2
      CMN_MACHIN(12) = 3
      CMN_MACHIN(13) = 4
      CMN_MACHIN(14) = 1
      CMN_MACHIN(15) = 2
      CMN_MACHIN(16) = 3
      A_NDIM = 6
      DO 118 IDX_K = 1, 2048
         A_A(IDX_K) = 1.0D0
  118 CONTINUE
      A_A(1) = -2.000000D0
      A_A(2) = 1.250000D0
      A_A(3) = 0.250000D0
      A_A(4) = -3.250000D0
      A_A(5) = 3.500000D0
      A_A(6) = -1.750000D0
      A_A(7) = 3.250000D0
      A_A(8) = 0.500000D0
      A_A(9) = -0.250000D0
      A_A(10) = 1.750000D0
      A_A(11) = -3.000000D0
      A_A(12) = -3.250000D0
      A_A(13) = -3.500000D0
      A_A(14) = 3.000000D0
      A_A(15) = 1.250000D0
      A_A(16) = 2.250000D0
      A_A(17) = 0.750000D0
      A_A(18) = 1.250000D0
      A_A(19) = -2.500000D0
      A_A(20) = 2.750000D0
      A_A(21) = 3.000000D0
      A_A(22) = -3.500000D0
      A_A(23) = 3.500000D0
      A_A(24) = 3.750000D0
      A_A(25) = 3.500000D0
      A_A(26) = 1.750000D0
      A_A(27) = -2.000000D0
      A_A(28) = -1.500000D0
      A_A(29) = 2.750000D0
      A_A(30) = 2.000000D0
      A_A(31) = -0.500000D0
      A_A(32) = 1.500000D0
      A_N = 6
      DO 119 IDX_K = 1, 2048
         A_B(IDX_K) = 1.0D0
  119 CONTINUE
      A_B(1) = -2.000000D0
      A_B(2) = 1.500000D0
      A_B(3) = -2.500000D0
      A_B(4) = -1.250000D0
      A_B(5) = -1.750000D0
      A_B(6) = 1.500000D0
      A_B(7) = 0.750000D0
      A_B(8) = -1.000000D0
      A_B(9) = -1.750000D0
      A_B(10) = 3.250000D0
      A_B(11) = 2.000000D0
      A_B(12) = -1.750000D0
      A_B(13) = 3.750000D0
      A_B(14) = 1.750000D0
      A_B(15) = 0.250000D0
      A_B(16) = 2.250000D0
      A_B(17) = 3.000000D0
      A_B(18) = 3.250000D0
      A_B(19) = -1.500000D0
      A_B(20) = 1.500000D0
      A_B(21) = 0.500000D0
      A_B(22) = -1.250000D0
      A_B(23) = -2.750000D0
      A_B(24) = -1.500000D0
      A_B(25) = 1.500000D0
      A_B(26) = 3.250000D0
      A_B(27) = -2.000000D0
      A_B(28) = 2.500000D0
      A_B(29) = -1.000000D0
      A_B(30) = -3.250000D0
      A_B(31) = 2.250000D0
      A_B(32) = 1.000000D0
      A_M = 1
      A_DETERM = -2.500000D0
      A_ISING = 4
      DO 120 IDX_K = 1, 2048
         A_INDEX(IDX_K) = 1
  120 CONTINUE
      A_INDEX(1) = 3
      A_INDEX(2) = 4
      A_INDEX(3) = 1
      A_INDEX(4) = 2
      A_INDEX(5) = 3
      A_INDEX(6) = 4
      A_INDEX(7) = 1
      A_INDEX(8) = 2
      A_INDEX(9) = 3
      A_INDEX(10) = 4
      A_INDEX(11) = 1
      A_INDEX(12) = 2
      A_INDEX(13) = 3
      A_INDEX(14) = 4
      A_INDEX(15) = 1
      A_INDEX(16) = 2
      A_INDEX(17) = 3
      A_INDEX(18) = 4
      A_INDEX(19) = 1
      A_INDEX(20) = 2
      A_INDEX(21) = 3
      A_INDEX(22) = 4
      A_INDEX(23) = 1
      A_INDEX(24) = 2
      A_INDEX(25) = 3
      A_INDEX(26) = 4
      A_INDEX(27) = 1
      A_INDEX(28) = 2
      A_INDEX(29) = 3
      A_INDEX(30) = 4
      A_INDEX(31) = 1
      A_INDEX(32) = 2
      CALL INVERD(A_NDIM, A_A, A_N, A_B, A_M, A_DETERM, A_ISING, A_INDEX)
      WRITE (6, 900) 3
      DO 121 IDX_K = 1, 2048
         IF (A_A(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'A', IDX_K, A_A(IDX_K)
         END IF
  121 CONTINUE
      DO 122 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'B', IDX_K, A_B(IDX_K)
         END IF
  122 CONTINUE
      WRITE (6, 916) 'DETERM', 1, A_DETERM
      WRITE (6, 908) 'ISING', 1, A_ISING
      DO 123 IDX_K = 1, 2048
         IF (A_INDEX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'INDEX', IDX_K, A_INDEX(IDX_K)
         END IF
  123 CONTINUE
      DO 124 IDX_K = 1, 2048
         IF (CMN_MACHIN(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'MACHIN', IDX_K, CMN_MACHIN(IDX_K)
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
