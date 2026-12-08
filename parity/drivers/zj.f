      PROGRAM ZJDR
C     Auto-generated bit-exact parity driver for ZJ (Rusty Etch).
      REAL A_ARG
      REAL ZJ, RES_VAL
      EXTERNAL ZJ
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_ARG = -0.500000E0
      RES_VAL = ZJ(A_ARG)
      WRITE (6, 900) 1
      WRITE (6, 908) 'RET', 1, RES_VAL
C     ---- CASE 2 ----
      A_ARG = -2.500000E0
      RES_VAL = ZJ(A_ARG)
      WRITE (6, 900) 2
      WRITE (6, 908) 'RET', 1, RES_VAL
C     ---- CASE 3 ----
      A_ARG = 1.750000E0
      RES_VAL = ZJ(A_ARG)
      WRITE (6, 900) 3
      WRITE (6, 908) 'RET', 1, RES_VAL
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
