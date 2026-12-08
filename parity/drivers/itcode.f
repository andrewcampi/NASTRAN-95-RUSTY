      PROGRAM ITCODR
C     Auto-generated bit-exact parity driver for ITCODE (Rusty Etch).
      INTEGER CMN_ITEMDT(2048)
      COMMON /ITEMDT/ CMN_ITEMDT
      INTEGER CMN_SYS(2048)
      COMMON /SYS/ CMN_SYS
      INTEGER A_ITEMX
      INTEGER ITCODE, RES_VAL
      EXTERNAL ITCODE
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
      DO 102 IDX_K = 1, 2048
         CMN_SYS(IDX_K) = 0
  102 CONTINUE
      CMN_SYS(1) = 2
      CMN_SYS(2) = 3
      CMN_SYS(3) = 4
      CMN_SYS(4) = 1
      CMN_SYS(5) = 2
      CMN_SYS(6) = 3
      CMN_SYS(7) = 4
      CMN_SYS(8) = 1
      CMN_SYS(9) = 2
      CMN_SYS(10) = 3
      CMN_SYS(11) = 4
      CMN_SYS(12) = 1
      CMN_SYS(13) = 2
      CMN_SYS(14) = 3
      CMN_SYS(15) = 4
      CMN_SYS(16) = 1
      A_ITEMX = 1
      RES_VAL = ITCODE(A_ITEMX)
      WRITE (6, 900) 1
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 103 IDX_K = 1, 2048
         IF (CMN_ITEMDT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ITEMDT', IDX_K, CMN_ITEMDT(IDX_K)
         END IF
  103 CONTINUE
      DO 104 IDX_K = 1, 2048
         IF (CMN_SYS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYS', IDX_K, CMN_SYS(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 2 ----
      DO 105 IDX_K = 1, 2048
         CMN_ITEMDT(IDX_K) = 0
  105 CONTINUE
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
      DO 106 IDX_K = 1, 2048
         CMN_SYS(IDX_K) = 0
  106 CONTINUE
      CMN_SYS(1) = 1
      CMN_SYS(2) = 2
      CMN_SYS(3) = 3
      CMN_SYS(4) = 4
      CMN_SYS(5) = 1
      CMN_SYS(6) = 2
      CMN_SYS(7) = 3
      CMN_SYS(8) = 4
      CMN_SYS(9) = 1
      CMN_SYS(10) = 2
      CMN_SYS(11) = 3
      CMN_SYS(12) = 4
      CMN_SYS(13) = 1
      CMN_SYS(14) = 2
      CMN_SYS(15) = 3
      CMN_SYS(16) = 4
      A_ITEMX = 0
      RES_VAL = ITCODE(A_ITEMX)
      WRITE (6, 900) 2
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 107 IDX_K = 1, 2048
         IF (CMN_ITEMDT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ITEMDT', IDX_K, CMN_ITEMDT(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (CMN_SYS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYS', IDX_K, CMN_SYS(IDX_K)
         END IF
  108 CONTINUE
C     ---- CASE 3 ----
      DO 109 IDX_K = 1, 2048
         CMN_ITEMDT(IDX_K) = 0
  109 CONTINUE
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
      DO 110 IDX_K = 1, 2048
         CMN_SYS(IDX_K) = 0
  110 CONTINUE
      CMN_SYS(1) = 4
      CMN_SYS(2) = 1
      CMN_SYS(3) = 2
      CMN_SYS(4) = 3
      CMN_SYS(5) = 4
      CMN_SYS(6) = 1
      CMN_SYS(7) = 2
      CMN_SYS(8) = 3
      CMN_SYS(9) = 4
      CMN_SYS(10) = 1
      CMN_SYS(11) = 2
      CMN_SYS(12) = 3
      CMN_SYS(13) = 4
      CMN_SYS(14) = 1
      CMN_SYS(15) = 2
      CMN_SYS(16) = 3
      A_ITEMX = -2
      RES_VAL = ITCODE(A_ITEMX)
      WRITE (6, 900) 3
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 111 IDX_K = 1, 2048
         IF (CMN_ITEMDT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ITEMDT', IDX_K, CMN_ITEMDT(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (CMN_SYS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYS', IDX_K, CMN_SYS(IDX_K)
         END IF
  112 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
