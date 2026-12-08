      PROGRAM SADODR
C     Auto-generated bit-exact parity driver for SADOTB (Rusty Etch).
      REAL A_A(3)
      REAL A_B(3)
      REAL SADOTB, RES_VAL
      EXTERNAL SADOTB
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 3
         A_A(IDX_K) = 0.0E0
  101 CONTINUE
      A_A(1) = -0.750000E0
      A_A(2) = 1.750000E0
      A_A(3) = 0.750000E0
      DO 102 IDX_K = 1, 3
         A_B(IDX_K) = 0.0E0
  102 CONTINUE
      A_B(1) = 2.000000E0
      A_B(2) = 3.500000E0
      A_B(3) = -2.750000E0
      RES_VAL = SADOTB(A_A, A_B)
      WRITE (6, 900) 1
      WRITE (6, 908) 'RET', 1, RES_VAL
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 3
         A_A(IDX_K) = 0.0E0
  103 CONTINUE
      A_A(1) = 0.000000E0
      A_A(2) = 0.000000E0
      A_A(3) = 0.000000E0
      DO 104 IDX_K = 1, 3
         A_B(IDX_K) = 0.0E0
  104 CONTINUE
      A_B(1) = 0.000000E0
      A_B(2) = 0.000000E0
      A_B(3) = 0.000000E0
      RES_VAL = SADOTB(A_A, A_B)
      WRITE (6, 900) 2
      WRITE (6, 908) 'RET', 1, RES_VAL
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 3
         A_A(IDX_K) = 0.0E0
  105 CONTINUE
      A_A(1) = 0.750000E0
      A_A(2) = -2.250000E0
      A_A(3) = -0.250000E0
      DO 106 IDX_K = 1, 3
         A_B(IDX_K) = 0.0E0
  106 CONTINUE
      A_B(1) = 3.250000E0
      A_B(2) = -0.250000E0
      A_B(3) = 3.000000E0
      RES_VAL = SADOTB(A_A, A_B)
      WRITE (6, 900) 3
      WRITE (6, 908) 'RET', 1, RES_VAL
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
