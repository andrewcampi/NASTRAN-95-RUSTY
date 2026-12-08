      PROGRAM IAPDDR
C     Auto-generated bit-exact parity driver for IAPD (Rusty Etch).
      INTEGER A_I
      INTEGER A_J
      INTEGER A_NC
      INTEGER A_NCRD
      INTEGER IAPD, RES_VAL
      EXTERNAL IAPD
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      A_I = 3
      A_J = 5
      A_NC = 2
      A_NCRD = 3
      RES_VAL = IAPD(A_I, A_J, A_NC, A_NCRD)
      WRITE (6, 900) 1
      WRITE (6, 908) 'RET', 1, RES_VAL
C     ---- CASE 2 ----
      A_I = 0
      A_J = 0
      A_NC = 0
      A_NCRD = 0
      RES_VAL = IAPD(A_I, A_J, A_NC, A_NCRD)
      WRITE (6, 900) 2
      WRITE (6, 908) 'RET', 1, RES_VAL
C     ---- CASE 3 ----
      A_I = -3
      A_J = -3
      A_NC = -2
      A_NCRD = -1
      RES_VAL = IAPD(A_I, A_J, A_NC, A_NCRD)
      WRITE (6, 900) 3
      WRITE (6, 908) 'RET', 1, RES_VAL
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
