      PROGRAM CSQRDR
C     Auto-generated bit-exact parity driver for CSQRTX (Rusty Etch).
      DOUBLE PRECISION A_XX(2)
      DOUBLE PRECISION A_Y(2)
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2
         A_XX(IDX_K) = 0.0D0
  101 CONTINUE
      A_XX(1) = -0.500000D0
      A_XX(2) = -1.250000D0
      DO 102 IDX_K = 1, 2
         A_Y(IDX_K) = 0.0D0
  102 CONTINUE
      A_Y(1) = -2.750000D0
      A_Y(2) = 3.750000D0
      CALL CSQRTX(A_XX, A_Y)
      WRITE (6, 900) 1
      WRITE (6, 916) 'Y', 1, A_Y(1)
      WRITE (6, 916) 'Y', 2, A_Y(2)
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 2
         A_XX(IDX_K) = 0.0D0
  103 CONTINUE
      A_XX(1) = 0.000000D0
      A_XX(2) = 0.000000D0
      DO 104 IDX_K = 1, 2
         A_Y(IDX_K) = 0.0D0
  104 CONTINUE
      A_Y(1) = 0.000000D0
      A_Y(2) = 0.000000D0
      CALL CSQRTX(A_XX, A_Y)
      WRITE (6, 900) 2
      WRITE (6, 916) 'Y', 1, A_Y(1)
      WRITE (6, 916) 'Y', 2, A_Y(2)
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 2
         A_XX(IDX_K) = 0.0D0
  105 CONTINUE
      A_XX(1) = -2.500000D0
      A_XX(2) = 1.500000D0
      DO 106 IDX_K = 1, 2
         A_Y(IDX_K) = 0.0D0
  106 CONTINUE
      A_Y(1) = 1.000000D0
      A_Y(2) = 0.750000D0
      CALL CSQRTX(A_XX, A_Y)
      WRITE (6, 900) 3
      WRITE (6, 916) 'Y', 1, A_Y(1)
      WRITE (6, 916) 'Y', 2, A_Y(2)
      STOP
  900 FORMAT ('CASE ', I2)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
