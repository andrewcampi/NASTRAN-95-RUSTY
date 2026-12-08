      PROGRAM ALG1DR
C     Auto-generated bit-exact parity driver for ALG18 (Rusty Etch).
      REAL A_BETA1
      REAL A_BETA2
      INTEGER A_I1
      INTEGER A_I2
      REAL A_FACT
      REAL A_X0
      REAL A_Y0
      REAL A_S0
      REAL A_XR
      REAL A_Y1
      REAL A_X1
      REAL A_Y2
      REAL A_RDIUS
      REAL A_S(80)
      REAL A_C1
      INTEGER IDX_K
C     ---- CASE 1 ----
      A_BETA1 = 1.500000E0
      A_BETA2 = -3.750000E0
      A_I1 = 1
      A_I2 = 4
      A_FACT = 2.500000E0
      A_X0 = -3.500000E0
      A_Y0 = 2.500000E0
      A_S0 = -2.250000E0
      A_XR = 1.750000E0
      A_Y1 = -2.500000E0
      A_X1 = -1.250000E0
      A_Y2 = 0.500000E0
      A_RDIUS = 2.000000E0
      DO 101 IDX_K = 1, 80
         A_S(IDX_K) = 0.0E0
  101 CONTINUE
      A_S(1) = -2.000000E0
      A_S(2) = 2.750000E0
      A_S(3) = 2.250000E0
      A_S(4) = -3.500000E0
      A_S(5) = -3.500000E0
      A_S(6) = 2.750000E0
      A_S(7) = 0.750000E0
      A_S(8) = -2.250000E0
      A_S(9) = -1.750000E0
      A_S(10) = 3.250000E0
      A_S(11) = 2.250000E0
      A_S(12) = -3.750000E0
      A_S(13) = -3.500000E0
      A_S(14) = -1.000000E0
      A_S(15) = -0.500000E0
      A_S(16) = 1.000000E0
      A_S(17) = -2.000000E0
      A_S(18) = 1.250000E0
      A_S(19) = -1.500000E0
      A_S(20) = 3.250000E0
      A_S(21) = -2.000000E0
      A_S(22) = 2.250000E0
      A_S(23) = 3.500000E0
      A_S(24) = 0.250000E0
      A_S(25) = -1.250000E0
      A_S(26) = 0.250000E0
      A_S(27) = -0.500000E0
      A_S(28) = -3.250000E0
      A_S(29) = -3.500000E0
      A_S(30) = 1.500000E0
      A_S(31) = 1.000000E0
      A_S(32) = -1.500000E0
      A_C1 = -0.750000E0
      CALL ALG18(A_BETA1, A_BETA2, A_I1, A_I2, A_FACT, A_X0, A_Y0, A_S0, A_XR, A_Y1, A_X1, A_Y2, A_RDIUS, A_S, A_C1)
      WRITE (6, 900) 1
      WRITE (6, 908) 'Y1', 1, A_Y1
      WRITE (6, 908) 'X1', 1, A_X1
      WRITE (6, 908) 'Y2', 1, A_Y2
      WRITE (6, 908) 'RDIUS', 1, A_RDIUS
      DO 102 IDX_K = 1, 80
         IF (A_S(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'S', IDX_K, A_S(IDX_K)
         END IF
  102 CONTINUE
C     ---- CASE 2 ----
      A_BETA1 = 2.250000E0
      A_BETA2 = 0.750000E0
      A_I1 = 2
      A_I2 = 5
      A_FACT = 3.250000E0
      A_X0 = 2.250000E0
      A_Y0 = -2.500000E0
      A_S0 = 2.750000E0
      A_XR = 3.500000E0
      A_Y1 = 3.750000E0
      A_X1 = 0.750000E0
      A_Y2 = -2.500000E0
      A_RDIUS = 2.750000E0
      DO 103 IDX_K = 1, 80
         A_S(IDX_K) = 0.0E0
  103 CONTINUE
      A_S(1) = 0.000000E0
      A_S(2) = 0.000000E0
      A_S(3) = 0.000000E0
      A_S(4) = -2.000000E0
      A_S(5) = -2.000000E0
      A_S(6) = -3.250000E0
      A_S(7) = 3.250000E0
      A_S(8) = -2.750000E0
      A_S(9) = -0.250000E0
      A_S(10) = -2.000000E0
      A_S(11) = -2.750000E0
      A_S(12) = -1.000000E0
      A_S(13) = -0.750000E0
      A_S(14) = 2.500000E0
      A_S(15) = -0.500000E0
      A_S(16) = 2.500000E0
      A_S(17) = -3.750000E0
      A_S(18) = -0.250000E0
      A_S(19) = 2.250000E0
      A_S(20) = -1.500000E0
      A_S(21) = 0.500000E0
      A_S(22) = 2.500000E0
      A_S(23) = 1.500000E0
      A_S(24) = -3.750000E0
      A_S(25) = 2.000000E0
      A_S(26) = -1.250000E0
      A_S(27) = -3.250000E0
      A_S(28) = -1.750000E0
      A_S(29) = -2.000000E0
      A_S(30) = -1.000000E0
      A_S(31) = 2.250000E0
      A_S(32) = 0.250000E0
      A_C1 = -1.250000E0
      CALL ALG18(A_BETA1, A_BETA2, A_I1, A_I2, A_FACT, A_X0, A_Y0, A_S0, A_XR, A_Y1, A_X1, A_Y2, A_RDIUS, A_S, A_C1)
      WRITE (6, 900) 2
      WRITE (6, 908) 'Y1', 1, A_Y1
      WRITE (6, 908) 'X1', 1, A_X1
      WRITE (6, 908) 'Y2', 1, A_Y2
      WRITE (6, 908) 'RDIUS', 1, A_RDIUS
      DO 104 IDX_K = 1, 80
         IF (A_S(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'S', IDX_K, A_S(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 3 ----
      A_BETA1 = 1.000000E0
      A_BETA2 = -1.000000E0
      A_I1 = 1
      A_I2 = 6
      A_FACT = -0.750000E0
      A_X0 = 2.250000E0
      A_Y0 = 1.250000E0
      A_S0 = 3.750000E0
      A_XR = 3.500000E0
      A_Y1 = 2.500000E0
      A_X1 = -0.250000E0
      A_Y2 = -2.250000E0
      A_RDIUS = -2.250000E0
      DO 105 IDX_K = 1, 80
         A_S(IDX_K) = 0.0E0
  105 CONTINUE
      A_S(1) = -2.500000E0
      A_S(2) = 0.750000E0
      A_S(3) = -2.000000E0
      A_S(4) = 0.750000E0
      A_S(5) = 0.500000E0
      A_S(6) = 2.500000E0
      A_S(7) = 3.000000E0
      A_S(8) = -1.250000E0
      A_S(9) = -1.750000E0
      A_S(10) = -3.500000E0
      A_S(11) = 1.250000E0
      A_S(12) = 2.000000E0
      A_S(13) = 3.500000E0
      A_S(14) = -1.750000E0
      A_S(15) = 1.500000E0
      A_S(16) = -0.250000E0
      A_S(17) = 1.250000E0
      A_S(18) = -2.000000E0
      A_S(19) = 1.750000E0
      A_S(20) = -3.000000E0
      A_S(21) = -3.500000E0
      A_S(22) = 1.750000E0
      A_S(23) = 2.250000E0
      A_S(24) = 2.000000E0
      A_S(25) = 3.750000E0
      A_S(26) = -3.000000E0
      A_S(27) = 1.750000E0
      A_S(28) = 2.000000E0
      A_S(29) = 3.000000E0
      A_S(30) = -3.000000E0
      A_S(31) = -3.000000E0
      A_S(32) = 1.250000E0
      A_C1 = -2.250000E0
      CALL ALG18(A_BETA1, A_BETA2, A_I1, A_I2, A_FACT, A_X0, A_Y0, A_S0, A_XR, A_Y1, A_X1, A_Y2, A_RDIUS, A_S, A_C1)
      WRITE (6, 900) 3
      WRITE (6, 908) 'Y1', 1, A_Y1
      WRITE (6, 908) 'X1', 1, A_X1
      WRITE (6, 908) 'Y2', 1, A_Y2
      WRITE (6, 908) 'RDIUS', 1, A_RDIUS
      DO 106 IDX_K = 1, 80
         IF (A_S(IDX_K) .NE. 0.0E0) THEN
            WRITE (6, 908) 'S', IDX_K, A_S(IDX_K)
         END IF
  106 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
