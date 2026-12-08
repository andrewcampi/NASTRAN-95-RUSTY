      PROGRAM DADODR
C     Auto-generated bit-exact parity driver for DADOTB (Rusty Etch).
      DOUBLE PRECISION A_A(3)
      DOUBLE PRECISION A_B(3)
      DOUBLE PRECISION DADOTB, RES_VAL
      EXTERNAL DADOTB
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 3
         A_A(IDX_K) = 0.0D0
  101 CONTINUE
      A_A(1) = -0.500000D0
      A_A(2) = -2.000000D0
      A_A(3) = -3.500000D0
      DO 102 IDX_K = 1, 3
         A_B(IDX_K) = 0.0D0
  102 CONTINUE
      A_B(1) = 0.750000D0
      A_B(2) = 1.250000D0
      A_B(3) = -1.250000D0
      RES_VAL = DADOTB(A_A, A_B)
      WRITE (6, 900) 1
      WRITE (6, 916) 'RET', 1, RES_VAL
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 3
         A_A(IDX_K) = 0.0D0
  103 CONTINUE
      A_A(1) = 0.000000D0
      A_A(2) = 0.000000D0
      A_A(3) = 0.000000D0
      DO 104 IDX_K = 1, 3
         A_B(IDX_K) = 0.0D0
  104 CONTINUE
      A_B(1) = 0.000000D0
      A_B(2) = 0.000000D0
      A_B(3) = 0.000000D0
      RES_VAL = DADOTB(A_A, A_B)
      WRITE (6, 900) 2
      WRITE (6, 916) 'RET', 1, RES_VAL
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 3
         A_A(IDX_K) = 0.0D0
  105 CONTINUE
      A_A(1) = -3.750000D0
      A_A(2) = 0.750000D0
      A_A(3) = -1.500000D0
      DO 106 IDX_K = 1, 3
         A_B(IDX_K) = 0.0D0
  106 CONTINUE
      A_B(1) = 0.250000D0
      A_B(2) = 1.500000D0
      A_B(3) = 1.500000D0
      RES_VAL = DADOTB(A_A, A_B)
      WRITE (6, 900) 3
      WRITE (6, 916) 'RET', 1, RES_VAL
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
