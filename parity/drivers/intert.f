      PROGRAM INTEDR
C     Auto-generated bit-exact parity driver for INTERT (Rusty Etch).
      INTEGER A_NL
      INTEGER A_NL1
      INTEGER A_NL2
      INTEGER A_NM
      REAL A_AJJ(2048)
      REAL A_TA(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_NL = 5
      A_NL1 = 5
      A_NL2 = 4
      A_NM = 3
      DO 101 IDX_K = 1, 2048
         A_AJJ(IDX_K) = 0.0E0
  101 CONTINUE
      A_AJJ(1) = 3.000000E0
      A_AJJ(2) = 3.750000E0
      A_AJJ(3) = 0.500000E0
      A_AJJ(4) = 2.000000E0
      A_AJJ(5) = 3.250000E0
      A_AJJ(6) = -1.750000E0
      A_AJJ(7) = -2.000000E0
      A_AJJ(8) = 1.000000E0
      A_AJJ(9) = 2.250000E0
      A_AJJ(10) = 3.000000E0
      A_AJJ(11) = 0.750000E0
      A_AJJ(12) = -2.500000E0
      A_AJJ(13) = -2.000000E0
      A_AJJ(14) = 3.250000E0
      A_AJJ(15) = -1.750000E0
      A_AJJ(16) = -1.500000E0
      A_AJJ(17) = -2.250000E0
      A_AJJ(18) = -1.250000E0
      A_AJJ(19) = -1.750000E0
      A_AJJ(20) = 2.750000E0
      A_AJJ(21) = 3.250000E0
      A_AJJ(22) = 1.500000E0
      A_AJJ(23) = 3.250000E0
      A_AJJ(24) = 2.250000E0
      A_AJJ(25) = 2.000000E0
      A_AJJ(26) = -1.500000E0
      A_AJJ(27) = -2.000000E0
      A_AJJ(28) = 2.500000E0
      A_AJJ(29) = -0.250000E0
      A_AJJ(30) = -3.750000E0
      A_AJJ(31) = -3.250000E0
      A_AJJ(32) = 1.750000E0
      DO 102 IDX_K = 1, 2048
         A_TA(IDX_K) = 0.0E0
  102 CONTINUE
      A_TA(1) = 0.250000E0
      A_TA(2) = -1.750000E0
      A_TA(3) = 2.250000E0
      A_TA(4) = -1.500000E0
      A_TA(5) = 2.250000E0
      A_TA(6) = 3.500000E0
      A_TA(7) = 2.500000E0
      A_TA(8) = 0.250000E0
      A_TA(9) = -1.750000E0
      A_TA(10) = -2.000000E0
      A_TA(11) = 1.000000E0
      A_TA(12) = 2.750000E0
      A_TA(13) = -2.750000E0
      A_TA(14) = -0.250000E0
      A_TA(15) = 1.500000E0
      A_TA(16) = -0.750000E0
      A_TA(17) = 1.000000E0
      A_TA(18) = -2.750000E0
      A_TA(19) = -3.250000E0
      A_TA(20) = 0.750000E0
      A_TA(21) = 2.250000E0
      A_TA(22) = -0.250000E0
      A_TA(23) = -3.500000E0
      A_TA(24) = 1.000000E0
      A_TA(25) = 0.250000E0
      A_TA(26) = 1.250000E0
      A_TA(27) = 2.000000E0
      A_TA(28) = 3.750000E0
      A_TA(29) = -3.000000E0
      A_TA(30) = 2.750000E0
      A_TA(31) = -3.250000E0
      A_TA(32) = 3.000000E0
      CALL INTERT(A_NL, A_NL1, A_NL2, A_NM, A_AJJ, A_TA)
      WRITE (6, 900) 1
      DO 103 IDX_K = 1, 2048
         IF (A_AJJ(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'AJJ', IDX_K, A_AJJ(IDX_K)
         END IF
  103 CONTINUE
C     ---- CASE 2 ----
      A_NL = 1
      A_NL1 = 1
      A_NL2 = 1
      A_NM = 1
      DO 104 IDX_K = 1, 2048
         A_AJJ(IDX_K) = 0.0E0
  104 CONTINUE
      A_AJJ(1) = 0.000000E0
      A_AJJ(2) = 0.000000E0
      A_AJJ(3) = 0.000000E0
      A_AJJ(4) = 3.000000E0
      A_AJJ(5) = 3.500000E0
      A_AJJ(6) = 2.500000E0
      A_AJJ(7) = -2.750000E0
      A_AJJ(8) = -1.750000E0
      A_AJJ(9) = 2.000000E0
      A_AJJ(10) = 1.250000E0
      A_AJJ(11) = 1.500000E0
      A_AJJ(12) = -3.750000E0
      A_AJJ(13) = 2.250000E0
      A_AJJ(14) = 0.500000E0
      A_AJJ(15) = -1.750000E0
      A_AJJ(16) = 0.000000E0
      A_AJJ(17) = -3.500000E0
      A_AJJ(18) = -0.250000E0
      A_AJJ(19) = 2.250000E0
      A_AJJ(20) = -0.250000E0
      A_AJJ(21) = -0.750000E0
      A_AJJ(22) = 3.250000E0
      A_AJJ(23) = -1.500000E0
      A_AJJ(24) = 0.750000E0
      A_AJJ(25) = 3.500000E0
      A_AJJ(26) = 2.500000E0
      A_AJJ(27) = 1.000000E0
      A_AJJ(28) = -0.250000E0
      A_AJJ(29) = 3.500000E0
      A_AJJ(30) = -1.250000E0
      A_AJJ(31) = -3.250000E0
      A_AJJ(32) = 0.750000E0
      DO 105 IDX_K = 1, 2048
         A_TA(IDX_K) = 0.0E0
  105 CONTINUE
      A_TA(1) = 0.000000E0
      A_TA(2) = 0.000000E0
      A_TA(3) = 0.000000E0
      A_TA(4) = -2.250000E0
      A_TA(5) = -0.750000E0
      A_TA(6) = 2.750000E0
      A_TA(7) = 3.250000E0
      A_TA(8) = -3.000000E0
      A_TA(9) = 0.750000E0
      A_TA(10) = -2.500000E0
      A_TA(11) = 3.500000E0
      A_TA(12) = 1.500000E0
      A_TA(13) = -2.750000E0
      A_TA(14) = 1.750000E0
      A_TA(15) = -2.500000E0
      A_TA(16) = -3.250000E0
      A_TA(17) = -2.250000E0
      A_TA(18) = 1.500000E0
      A_TA(19) = 3.250000E0
      A_TA(20) = 0.250000E0
      A_TA(21) = -2.500000E0
      A_TA(22) = 2.750000E0
      A_TA(23) = -1.000000E0
      A_TA(24) = -0.750000E0
      A_TA(25) = 0.750000E0
      A_TA(26) = 0.000000E0
      A_TA(27) = 0.500000E0
      A_TA(28) = -2.000000E0
      A_TA(29) = 1.500000E0
      A_TA(30) = 3.000000E0
      A_TA(31) = -1.000000E0
      A_TA(32) = 0.000000E0
      CALL INTERT(A_NL, A_NL1, A_NL2, A_NM, A_AJJ, A_TA)
      WRITE (6, 900) 2
      DO 106 IDX_K = 1, 2048
         IF (A_AJJ(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'AJJ', IDX_K, A_AJJ(IDX_K)
         END IF
  106 CONTINUE
C     ---- CASE 3 ----
      A_NL = 1
      A_NL1 = 3
      A_NL2 = 1
      A_NM = 2
      DO 107 IDX_K = 1, 2048
         A_AJJ(IDX_K) = 0.0E0
  107 CONTINUE
      A_AJJ(1) = -1.250000E0
      A_AJJ(2) = -0.750000E0
      A_AJJ(3) = -0.750000E0
      A_AJJ(4) = -2.250000E0
      A_AJJ(5) = 2.250000E0
      A_AJJ(6) = -0.750000E0
      A_AJJ(7) = -3.750000E0
      A_AJJ(8) = -0.500000E0
      A_AJJ(9) = 0.750000E0
      A_AJJ(10) = -0.500000E0
      A_AJJ(11) = 1.500000E0
      A_AJJ(12) = 2.000000E0
      A_AJJ(13) = 2.000000E0
      A_AJJ(14) = -0.500000E0
      A_AJJ(15) = 2.000000E0
      A_AJJ(16) = 3.000000E0
      A_AJJ(17) = 1.000000E0
      A_AJJ(18) = 1.500000E0
      A_AJJ(19) = 3.750000E0
      A_AJJ(20) = 1.000000E0
      A_AJJ(21) = -1.000000E0
      A_AJJ(22) = -3.500000E0
      A_AJJ(23) = 0.750000E0
      A_AJJ(24) = -0.750000E0
      A_AJJ(25) = -3.250000E0
      A_AJJ(26) = 0.750000E0
      A_AJJ(27) = -1.750000E0
      A_AJJ(28) = -1.250000E0
      A_AJJ(29) = -3.750000E0
      A_AJJ(30) = 3.750000E0
      A_AJJ(31) = 0.750000E0
      A_AJJ(32) = 1.000000E0
      DO 108 IDX_K = 1, 2048
         A_TA(IDX_K) = 0.0E0
  108 CONTINUE
      A_TA(1) = -2.000000E0
      A_TA(2) = 2.750000E0
      A_TA(3) = 0.750000E0
      A_TA(4) = 0.750000E0
      A_TA(5) = -0.250000E0
      A_TA(6) = -2.250000E0
      A_TA(7) = -3.000000E0
      A_TA(8) = 1.000000E0
      A_TA(9) = 0.500000E0
      A_TA(10) = -0.250000E0
      A_TA(11) = 1.250000E0
      A_TA(12) = 3.250000E0
      A_TA(13) = -2.000000E0
      A_TA(14) = 1.250000E0
      A_TA(15) = 2.750000E0
      A_TA(16) = 0.250000E0
      A_TA(17) = 1.250000E0
      A_TA(18) = -3.000000E0
      A_TA(19) = 0.750000E0
      A_TA(20) = 2.750000E0
      A_TA(21) = 3.000000E0
      A_TA(22) = -3.000000E0
      A_TA(23) = 3.500000E0
      A_TA(24) = 1.500000E0
      A_TA(25) = 0.500000E0
      A_TA(26) = -0.750000E0
      A_TA(27) = 3.000000E0
      A_TA(28) = 0.250000E0
      A_TA(29) = -0.750000E0
      A_TA(30) = -3.750000E0
      A_TA(31) = 2.250000E0
      A_TA(32) = -1.500000E0
      CALL INTERT(A_NL, A_NL1, A_NL2, A_NM, A_AJJ, A_TA)
      WRITE (6, 900) 3
      DO 109 IDX_K = 1, 2048
         IF (A_AJJ(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'AJJ', IDX_K, A_AJJ(IDX_K)
         END IF
  109 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
