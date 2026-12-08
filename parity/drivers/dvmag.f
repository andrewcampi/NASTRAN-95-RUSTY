      PROGRAM DVMADR
C     Auto-generated bit-exact parity driver for DVMAG (Rusty Etch).
      DOUBLE PRECISION A_V1(3)
      DOUBLE PRECISION A_EPS
      DOUBLE PRECISION DVMAG, RES_VAL
      EXTERNAL DVMAG
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 3
         A_V1(IDX_K) = 0.0D0
  101 CONTINUE
      A_V1(1) = -2.500000D0
      A_V1(2) = 2.750000D0
      A_V1(3) = -1.000000D0
      A_EPS = -1.500000D0
      RES_VAL = DVMAG(A_V1, A_EPS)
      WRITE (6, 900) 1
      WRITE (6, 916) 'RET', 1, RES_VAL
C     ---- CASE 2 ----
      DO 102 IDX_K = 1, 3
         A_V1(IDX_K) = 0.0D0
  102 CONTINUE
      A_V1(1) = 0.000000D0
      A_V1(2) = 0.000000D0
      A_V1(3) = 0.000000D0
      A_EPS = 0.250000D0
      RES_VAL = DVMAG(A_V1, A_EPS)
      WRITE (6, 900) 2
      WRITE (6, 916) 'RET', 1, RES_VAL
C     ---- CASE 3 ----
      DO 103 IDX_K = 1, 3
         A_V1(IDX_K) = 0.0D0
  103 CONTINUE
      A_V1(1) = -3.000000D0
      A_V1(2) = -2.500000D0
      A_V1(3) = -0.500000D0
      A_EPS = -1.750000D0
      RES_VAL = DVMAG(A_V1, A_EPS)
      WRITE (6, 900) 3
      WRITE (6, 916) 'RET', 1, RES_VAL
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
