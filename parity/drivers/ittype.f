      PROGRAM ITTYDR
C     Auto-generated bit-exact parity driver for ITTYPE (Rusty Etch).
      INTEGER CMN_ITEMDT(2048)
      COMMON /ITEMDT/ CMN_ITEMDT
      INTEGER A_ITEMX
      INTEGER ITTYPE, RES_VAL
      EXTERNAL ITTYPE
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_ITEMDT(IDX_K) = 0
  101 CONTINUE
      CMN_ITEMDT(1) = 2
      CMN_ITEMDT(2) = 3
      CMN_ITEMDT(3) = 4
      CMN_ITEMDT(4) = 1
      CMN_ITEMDT(5) = 2
      CMN_ITEMDT(6) = 3
      CMN_ITEMDT(7) = 4
      CMN_ITEMDT(8) = 1
      CMN_ITEMDT(9) = 2
      CMN_ITEMDT(10) = 3
      CMN_ITEMDT(11) = 4
      CMN_ITEMDT(12) = 1
      CMN_ITEMDT(13) = 2
      CMN_ITEMDT(14) = 3
      CMN_ITEMDT(15) = 4
      CMN_ITEMDT(16) = 1
      A_ITEMX = 3
      RES_VAL = ITTYPE(A_ITEMX)
      WRITE (6, 900) 1
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 102 IDX_K = 1, 2048
         IF (CMN_ITEMDT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ITEMDT', IDX_K, CMN_ITEMDT(IDX_K)
         END IF
  102 CONTINUE
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 2048
         CMN_ITEMDT(IDX_K) = 0
  103 CONTINUE
      CMN_ITEMDT(1) = 1
      CMN_ITEMDT(2) = 2
      CMN_ITEMDT(3) = 3
      CMN_ITEMDT(4) = 4
      CMN_ITEMDT(5) = 1
      CMN_ITEMDT(6) = 2
      CMN_ITEMDT(7) = 3
      CMN_ITEMDT(8) = 4
      CMN_ITEMDT(9) = 1
      CMN_ITEMDT(10) = 2
      CMN_ITEMDT(11) = 3
      CMN_ITEMDT(12) = 4
      CMN_ITEMDT(13) = 1
      CMN_ITEMDT(14) = 2
      CMN_ITEMDT(15) = 3
      CMN_ITEMDT(16) = 4
      A_ITEMX = 0
      RES_VAL = ITTYPE(A_ITEMX)
      WRITE (6, 900) 2
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 104 IDX_K = 1, 2048
         IF (CMN_ITEMDT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ITEMDT', IDX_K, CMN_ITEMDT(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 2048
         CMN_ITEMDT(IDX_K) = 0
  105 CONTINUE
      CMN_ITEMDT(1) = 4
      CMN_ITEMDT(2) = 1
      CMN_ITEMDT(3) = 2
      CMN_ITEMDT(4) = 3
      CMN_ITEMDT(5) = 4
      CMN_ITEMDT(6) = 1
      CMN_ITEMDT(7) = 2
      CMN_ITEMDT(8) = 3
      CMN_ITEMDT(9) = 4
      CMN_ITEMDT(10) = 1
      CMN_ITEMDT(11) = 2
      CMN_ITEMDT(12) = 3
      CMN_ITEMDT(13) = 4
      CMN_ITEMDT(14) = 1
      CMN_ITEMDT(15) = 2
      CMN_ITEMDT(16) = 3
      A_ITEMX = -2
      RES_VAL = ITTYPE(A_ITEMX)
      WRITE (6, 900) 3
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 106 IDX_K = 1, 2048
         IF (CMN_ITEMDT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ITEMDT', IDX_K, CMN_ITEMDT(IDX_K)
         END IF
  106 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
