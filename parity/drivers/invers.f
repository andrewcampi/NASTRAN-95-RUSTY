      PROGRAM INVEDR
C     Auto-generated bit-exact parity driver for INVERS (Rusty Etch).
      INTEGER CMN_MACHIN(2048)
      COMMON /MACHIN/ CMN_MACHIN
      INTEGER A_NDIM
      REAL A_A(2048)
      INTEGER A_N
      REAL A_B(2048)
      INTEGER A_M
      REAL A_DETERM
      INTEGER A_ISING
      INTEGER A_INDEX(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_MACHIN(IDX_K) = 0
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
         A_A(IDX_K) = 0.0E0
  102 CONTINUE
      A_A(1) = -3.750000E0
      A_A(2) = -2.000000E0
      A_A(3) = 0.750000E0
      A_A(4) = 2.500000E0
      A_A(5) = -2.750000E0
      A_A(6) = 1.500000E0
      A_A(7) = -1.750000E0
      A_A(8) = -1.250000E0
      A_A(9) = -1.750000E0
      A_A(10) = -2.250000E0
      A_A(11) = 3.500000E0
      A_A(12) = 1.000000E0
      A_A(13) = 2.000000E0
      A_A(14) = 3.250000E0
      A_A(15) = 0.750000E0
      A_A(16) = 0.250000E0
      A_A(17) = -3.750000E0
      A_A(18) = 0.750000E0
      A_A(19) = 2.500000E0
      A_A(20) = 3.000000E0
      A_A(21) = -1.750000E0
      A_A(22) = -0.500000E0
      A_A(23) = 0.500000E0
      A_A(24) = -0.500000E0
      A_A(25) = 1.500000E0
      A_A(26) = 0.750000E0
      A_A(27) = 3.000000E0
      A_A(28) = -0.500000E0
      A_A(29) = -1.500000E0
      A_A(30) = 0.250000E0
      A_A(31) = -3.250000E0
      A_A(32) = -2.750000E0
      A_N = 4
      DO 103 IDX_K = 1, 2048
         A_B(IDX_K) = 0.0E0
  103 CONTINUE
      A_B(1) = -1.500000E0
      A_B(2) = 3.500000E0
      A_B(3) = 3.000000E0
      A_B(4) = 3.000000E0
      A_B(5) = 0.750000E0
      A_B(6) = -3.500000E0
      A_B(7) = -3.250000E0
      A_B(8) = 2.000000E0
      A_B(9) = 1.000000E0
      A_B(10) = 3.250000E0
      A_B(11) = 0.250000E0
      A_B(12) = 1.000000E0
      A_B(13) = 2.750000E0
      A_B(14) = -3.250000E0
      A_B(15) = -2.000000E0
      A_B(16) = -2.750000E0
      A_B(17) = -1.250000E0
      A_B(18) = 3.750000E0
      A_B(19) = 3.500000E0
      A_B(20) = -1.500000E0
      A_B(21) = -2.750000E0
      A_B(22) = 0.500000E0
      A_B(23) = 1.000000E0
      A_B(24) = 0.750000E0
      A_B(25) = 3.500000E0
      A_B(26) = 2.000000E0
      A_B(27) = -1.750000E0
      A_B(28) = -2.000000E0
      A_B(29) = 1.750000E0
      A_B(30) = 3.750000E0
      A_B(31) = 2.500000E0
      A_B(32) = -1.750000E0
      A_M = 4
      A_DETERM = -1.500000E0
      A_ISING = 1
      DO 104 IDX_K = 1, 2048
         A_INDEX(IDX_K) = 0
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
      CALL INVERS(A_NDIM, A_A, A_N, A_B, A_M, A_DETERM, A_ISING, A_INDEX)
      WRITE (6, 900) 1
      DO 105 IDX_K = 1, 2048
         IF (A_A(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'A', IDX_K, A_A(IDX_K)
         END IF
  105 CONTINUE
      DO 106 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  106 CONTINUE
      WRITE (6, 908) 'DETERM', 1, A_DETERM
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
         CMN_MACHIN(IDX_K) = 0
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
         A_A(IDX_K) = 0.0E0
  110 CONTINUE
      A_A(1) = 1.250000E0
      A_A(2) = 0.250000E0
      A_A(3) = 2.000000E0
      A_A(4) = -2.250000E0
      A_A(5) = -1.500000E0
      A_A(6) = -3.500000E0
      A_A(7) = 3.250000E0
      A_A(8) = 3.750000E0
      A_A(9) = -2.500000E0
      A_A(10) = 3.000000E0
      A_A(11) = -0.750000E0
      A_A(12) = -3.000000E0
      A_A(13) = -1.500000E0
      A_A(14) = -1.500000E0
      A_A(15) = 3.250000E0
      A_A(16) = 3.000000E0
      A_A(17) = 3.500000E0
      A_A(18) = -3.000000E0
      A_A(19) = -3.000000E0
      A_A(20) = 3.500000E0
      A_A(21) = 0.750000E0
      A_A(22) = 2.500000E0
      A_A(23) = 1.250000E0
      A_A(24) = 0.250000E0
      A_A(25) = -0.750000E0
      A_A(26) = -3.000000E0
      A_A(27) = 3.250000E0
      A_A(28) = -2.000000E0
      A_A(29) = -0.250000E0
      A_A(30) = -1.250000E0
      A_A(31) = -3.500000E0
      A_A(32) = -3.000000E0
      A_N = 3
      DO 111 IDX_K = 1, 2048
         A_B(IDX_K) = 0.0E0
  111 CONTINUE
      A_B(1) = 2.750000E0
      A_B(2) = -1.500000E0
      A_B(3) = 0.500000E0
      A_B(4) = -0.250000E0
      A_B(5) = 1.500000E0
      A_B(6) = 0.500000E0
      A_B(7) = 3.500000E0
      A_B(8) = -0.500000E0
      A_B(9) = 3.500000E0
      A_B(10) = 0.750000E0
      A_B(11) = 0.500000E0
      A_B(12) = -1.750000E0
      A_B(13) = -0.500000E0
      A_B(14) = 1.000000E0
      A_B(15) = 1.250000E0
      A_B(16) = -2.250000E0
      A_B(17) = 1.500000E0
      A_B(18) = 3.250000E0
      A_B(19) = 1.250000E0
      A_B(20) = -3.250000E0
      A_B(21) = -0.750000E0
      A_B(22) = 0.750000E0
      A_B(23) = 0.750000E0
      A_B(24) = 0.750000E0
      A_B(25) = -0.250000E0
      A_B(26) = -0.750000E0
      A_B(27) = 1.000000E0
      A_B(28) = 3.000000E0
      A_B(29) = 2.250000E0
      A_B(30) = -1.500000E0
      A_B(31) = 3.000000E0
      A_B(32) = -0.500000E0
      A_M = 1
      A_DETERM = 1.250000E0
      A_ISING = 1
      DO 112 IDX_K = 1, 2048
         A_INDEX(IDX_K) = 0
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
      CALL INVERS(A_NDIM, A_A, A_N, A_B, A_M, A_DETERM, A_ISING, A_INDEX)
      WRITE (6, 900) 2
      DO 113 IDX_K = 1, 2048
         IF (A_A(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'A', IDX_K, A_A(IDX_K)
         END IF
  113 CONTINUE
      DO 114 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  114 CONTINUE
      WRITE (6, 908) 'DETERM', 1, A_DETERM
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
         CMN_MACHIN(IDX_K) = 0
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
         A_A(IDX_K) = 0.0E0
  118 CONTINUE
      A_A(1) = 1.750000E0
      A_A(2) = -2.000000E0
      A_A(3) = -1.500000E0
      A_A(4) = -2.250000E0
      A_A(5) = 0.500000E0
      A_A(6) = -1.000000E0
      A_A(7) = -3.250000E0
      A_A(8) = -3.000000E0
      A_A(9) = 3.750000E0
      A_A(10) = 0.750000E0
      A_A(11) = -2.750000E0
      A_A(12) = 2.250000E0
      A_A(13) = -0.250000E0
      A_A(14) = 3.750000E0
      A_A(15) = -1.750000E0
      A_A(16) = 0.750000E0
      A_A(17) = 1.000000E0
      A_A(18) = -1.000000E0
      A_A(19) = 2.000000E0
      A_A(20) = -1.250000E0
      A_A(21) = -1.000000E0
      A_A(22) = -0.500000E0
      A_A(23) = 3.500000E0
      A_A(24) = 1.500000E0
      A_A(25) = 0.750000E0
      A_A(26) = 0.250000E0
      A_A(27) = 2.750000E0
      A_A(28) = -1.750000E0
      A_A(29) = 0.750000E0
      A_A(30) = -0.500000E0
      A_A(31) = 2.000000E0
      A_A(32) = -3.000000E0
      A_N = 6
      DO 119 IDX_K = 1, 2048
         A_B(IDX_K) = 0.0E0
  119 CONTINUE
      A_B(1) = -1.000000E0
      A_B(2) = 1.250000E0
      A_B(3) = -0.500000E0
      A_B(4) = 3.500000E0
      A_B(5) = -3.000000E0
      A_B(6) = -1.000000E0
      A_B(7) = -2.500000E0
      A_B(8) = 0.250000E0
      A_B(9) = 0.250000E0
      A_B(10) = -3.750000E0
      A_B(11) = -2.000000E0
      A_B(12) = -2.500000E0
      A_B(13) = 0.500000E0
      A_B(14) = 0.250000E0
      A_B(15) = 1.000000E0
      A_B(16) = 1.000000E0
      A_B(17) = 0.750000E0
      A_B(18) = 3.750000E0
      A_B(19) = -2.500000E0
      A_B(20) = 2.500000E0
      A_B(21) = 2.250000E0
      A_B(22) = -0.500000E0
      A_B(23) = -2.500000E0
      A_B(24) = 1.750000E0
      A_B(25) = -1.500000E0
      A_B(26) = -3.750000E0
      A_B(27) = 3.500000E0
      A_B(28) = 0.500000E0
      A_B(29) = -0.500000E0
      A_B(30) = 2.250000E0
      A_B(31) = -3.750000E0
      A_B(32) = -0.500000E0
      A_M = 3
      A_DETERM = -0.500000E0
      A_ISING = 4
      DO 120 IDX_K = 1, 2048
         A_INDEX(IDX_K) = 0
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
      CALL INVERS(A_NDIM, A_A, A_N, A_B, A_M, A_DETERM, A_ISING, A_INDEX)
      WRITE (6, 900) 3
      DO 121 IDX_K = 1, 2048
         IF (A_A(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'A', IDX_K, A_A(IDX_K)
         END IF
  121 CONTINUE
      DO 122 IDX_K = 1, 2048
         IF (A_B(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'B', IDX_K, A_B(IDX_K)
         END IF
  122 CONTINUE
      WRITE (6, 908) 'DETERM', 1, A_DETERM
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
